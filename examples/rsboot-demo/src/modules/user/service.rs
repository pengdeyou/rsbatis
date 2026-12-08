//! `User` 服务：密码哈希、登录、角色/部门/用户组绑定、菜单与权限聚合。
//!
//! 通用 CRUD 仍来自 `CrudService` 的默认实现，这里只覆盖有用户特有语义的钩子
//! （唯一账号文案、密码加密、删除时清理关系表），其余方法对应 Python 版
//! `UserService` 的 `authenticate / bindRoles / bindDepts / bindGroups /
//! roleIds / permissions / menus` 等。

use super::User;
use crate::common::as_role_id;
use crate::common::build_tree;
use crate::common::new_uuid;
use crate::common::{self, CrudService};
use crate::common::{hash_password, verify_password};
use crate::common::{BizError, BizResult};
use crate::common::{Model, Patch};
use crate::modules::dept::Dept;
use crate::modules::menu::Menu;
use crate::modules::permission::Permission;
use crate::modules::role::Role;
use crate::modules::role_menu::RoleMenu;
use crate::modules::user_dept::UserDept;
use crate::modules::user_group::UserGroup;
use crate::modules::user_role::UserRole;
use rsbatis::{delete as delete_stmt, select, Engine, Session};
use serde_json::{json, Value};

/// 模块自定义方法的载体；通用 CRUD 不经过它。
pub struct UserService<'a> {
    pub db: &'a mut Session<Engine>,
}

impl<'a> UserService<'a> {
    pub fn new(db: &'a mut Session<Engine>) -> Self {
        Self { db }
    }

    // ---------------- 登录 / 密码 ----------------

    /// 校验账号密码；账号不存在、密码错误都返回同一个 401（不泄露账号是否存在）。
    pub fn authenticate(&mut self, username: &str, raw_password: &str) -> BizResult<User> {
        let mut stmt = select::<User>().and_filter(User::username().eq(username.to_string()));
        stmt = stmt.and_filter(User::deleted_at().is_null());
        let user = self.db.one::<User>(&stmt).map_err(BizError::from_db)?;
        let Some(user) = user else {
            return Err(BizError::unauthorized("账号或密码错误"));
        };
        if !verify_password(raw_password, user.password.as_deref().unwrap_or("")) {
            return Err(BizError::unauthorized("账号或密码错误"));
        }
        if user.enable != 1 {
            return Err(BizError::forbidden("账号已被禁用"));
        }
        Ok(user)
    }

    /// 重置密码：入参明文，落库前 hash，同时刷新 `updated_at`。
    pub fn reset_password(&mut self, uid: i64, raw_password: &str) -> BizResult<User> {
        let mut user = User::get(self.db, uid)?;
        if raw_password.len() < 6 {
            return Err(BizError::validation("password 必填且不少于 6 位"));
        }
        user.password = Some(hash_password(raw_password));
        user.touch_update(chrono::Local::now().naive_local());
        self.db.save(&user).map_err(BizError::from_db)?;
        Ok(user)
    }

    // ---------------- 绑定关系 ----------------

    pub fn bind_roles(&mut self, uid: i64, role_ids: Vec<i64>) -> BizResult<()> {
        let user = User::get(self.db, uid)?;
        self.db
            .execute(delete_stmt::<UserRole>().and_filter(UserRole::user_id().eq(user.id)))
            .map_err(BizError::from_db)?;
        for rid in &role_ids {
            self.db
                .insert(&UserRole {
                    id: 0,
                    user_id: user.id,
                    role_id: *rid,
                })
                .map_err(BizError::from_db)?;
        }
        Ok(())
    }

    pub fn bind_depts(&mut self, uid: i64, dept_ids: Vec<i64>) -> BizResult<()> {
        let user = User::get(self.db, uid)?;
        self.db
            .execute(delete_stmt::<UserDept>().and_filter(UserDept::user_id().eq(user.id)))
            .map_err(BizError::from_db)?;
        for did in &dept_ids {
            self.db
                .insert(&UserDept {
                    id: 0,
                    user_id: user.id,
                    dept_id: *did,
                })
                .map_err(BizError::from_db)?;
        }
        Ok(())
    }

    /// 覆盖式绑定用户组：先校验全部存在，再清空重写（避免"清了一半失败"）。
    pub fn bind_groups(&mut self, uid: i64, group_ids: Vec<i64>) -> BizResult<()> {
        let user = User::get(self.db, uid)?;
        let groups = self.groups_by_ids(&group_ids)?;
        let found: Vec<i64> = groups.iter().map(|g| g.id).collect();
        let missing: Vec<String> = group_ids
            .iter()
            .filter(|id| !found.contains(id))
            .map(|id| id.to_string())
            .collect();
        if !missing.is_empty() {
            return Err(BizError::not_found(format!(
                "用户组不存在: {}",
                missing.join(", ")
            )));
        }

        self.db
            .execute(
                delete_stmt::<crate::common::UserGroupRel>()
                    .and_filter(crate::common::UserGroupRel::user_id().eq(user.id)),
            )
            .map_err(BizError::from_db)?;
        for gid in &group_ids {
            self.db
                .insert(&crate::common::UserGroupRel {
                    id: 0,
                    user_id: user.id,
                    group_id: *gid,
                })
                .map_err(BizError::from_db)?;
        }
        Ok(())
    }

    pub fn group_ids(&mut self, uid: i64) -> BizResult<Vec<i64>> {
        User::get(self.db, uid)?;
        let rows = self
            .db
            .all::<crate::common::UserGroupRel>(
                &select::<crate::common::UserGroupRel>()
                    .and_filter(crate::common::UserGroupRel::user_id().eq(uid)),
            )
            .map_err(BizError::from_db)?;
        Ok(rows.iter().map(|r| r.group_id).collect())
    }

    pub fn group_vos(&mut self, uid: i64) -> BizResult<Vec<Value>> {
        let ids = self.group_ids(uid)?;
        let groups = self.groups_by_ids(&ids)?;
        Ok(groups
            .iter()
            .map(|g| {
                json!({
                    "id": g.id,
                    "group_name": g.group_name,
                    "group_code": g.group_code,
                    "parent_id": g.parent_id,
                })
            })
            .collect())
    }

    /// 加入用户组；已在组内视为幂等，返回 `false`。
    pub fn add_group(&mut self, uid: i64, gid: i64) -> BizResult<bool> {
        let user = User::get(self.db, uid)?;
        let group = UserGroup::get(self.db, gid)?;

        if self.group_rel_id(user.id, group.id)?.is_some() {
            return Ok(false);
        }
        self.db
            .insert(&crate::common::UserGroupRel {
                id: 0,
                user_id: user.id,
                group_id: group.id,
            })
            .map_err(BizError::from_db)?;
        Ok(true)
    }

    /// 移出用户组；本来不在组内时 404。
    pub fn remove_group(&mut self, uid: i64, gid: i64) -> BizResult<()> {
        User::get(self.db, uid)?;
        let Some(rel_id) = self.group_rel_id(uid, gid)? else {
            return Err(BizError::not_found(format!(
                "用户 id={uid} 不在用户组 {gid} 内"
            )));
        };
        self.db
            .execute(
                delete_stmt::<crate::common::UserGroupRel>()
                    .and_filter(crate::common::UserGroupRel::id().eq(rel_id)),
            )
            .map_err(BizError::from_db)?;
        Ok(())
    }

    fn group_rel_id(&mut self, uid: i64, gid: i64) -> BizResult<Option<i64>> {
        let rows = self
            .db
            .all::<crate::common::UserGroupRel>(
                &select::<crate::common::UserGroupRel>()
                    .and_filter(crate::common::UserGroupRel::user_id().eq(uid))
                    .and_filter(crate::common::UserGroupRel::group_id().eq(gid)),
            )
            .map_err(BizError::from_db)?;
        Ok(rows.first().map(|r| r.id))
    }

    fn groups_by_ids(&mut self, ids: &[i64]) -> BizResult<Vec<UserGroup>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let rows = self
            .db
            .all::<UserGroup>(
                &select::<UserGroup>()
                    .and_filter(UserGroup::id().in_(ids.to_vec()))
                    .and_filter(UserGroup::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)?;
        Ok(rows)
    }

    // ---------------- 聚合查询 ----------------

    /// 用户直接绑定的角色 + 沿 `parent_id` 向上补的祖先角色（权限向上继承）。
    pub fn role_ids(&mut self, uid: i64) -> BizResult<Vec<i64>> {
        User::get(self.db, uid)?;
        let direct = self
            .db
            .all::<UserRole>(&select::<UserRole>().and_filter(UserRole::user_id().eq(uid)))
            .map_err(BizError::from_db)?;
        if direct.is_empty() {
            return Ok(Vec::new());
        }

        let directs: Vec<i64> = direct.iter().map(|r| r.role_id).collect();
        let roles = self
            .db
            .all::<Role>(
                &select::<Role>()
                    .and_filter(Role::id().in_(directs))
                    .and_filter(Role::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)?;
        let all = self
            .db
            .all::<Role>(&select::<Role>().and_filter(Role::deleted_at().is_null()))
            .map_err(BizError::from_db)?;
        let by_id: std::collections::HashMap<i64, Role> =
            all.into_iter().map(|r| (r.id, r)).collect();

        let mut ids: std::collections::BTreeSet<i64> = roles.iter().map(|r| r.id).collect();
        for role in &roles {
            let mut parent = by_id.get(&role.parent_id);
            while let Some(p) = parent {
                if !ids.insert(p.id) {
                    // 已经在集合里说明祖先链处理过（也顺手挡住环）
                    break;
                }
                parent = by_id.get(&p.parent_id);
            }
        }
        Ok(ids.into_iter().collect())
    }

    pub fn role_vos(&mut self, uid: i64) -> BizResult<Vec<Value>> {
        User::get(self.db, uid)?;
        let rows = self
            .db
            .all::<UserRole>(&select::<UserRole>().and_filter(UserRole::user_id().eq(uid)))
            .map_err(BizError::from_db)?;
        if rows.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<i64> = rows.iter().map(|r| r.role_id).collect();
        let roles = self
            .db
            .all::<Role>(
                &select::<Role>()
                    .and_filter(Role::id().in_(ids))
                    .and_filter(Role::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)?;
        Ok(roles
            .iter()
            .map(|r| json!({"id": r.id, "role_name": r.role_name, "parent_id": r.parent_id}))
            .collect())
    }

    pub fn dept_vos(&mut self, uid: i64) -> BizResult<Vec<Value>> {
        User::get(self.db, uid)?;
        let rows = self
            .db
            .all::<UserDept>(&select::<UserDept>().and_filter(UserDept::user_id().eq(uid)))
            .map_err(BizError::from_db)?;
        if rows.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<i64> = rows.iter().map(|r| r.dept_id).collect();
        let depts = self
            .db
            .all::<Dept>(
                &select::<Dept>()
                    .and_filter(Dept::id().in_(ids))
                    .and_filter(Dept::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)?;
        Ok(depts
            .iter()
            .map(|d| {
                json!({
                    "id": d.id,
                    "dept_name": d.dept_name,
                    "full_name": d.full_name,
                })
            })
            .collect())
    }

    /// 用户可访问的接口策略：`permission.v0` = 角色 id，v1 = 路径，v2 = 方法。
    pub fn permissions(&mut self, uid: i64) -> BizResult<Vec<Value>> {
        let role_ids: Vec<String> = self
            .role_ids(uid)?
            .iter()
            .map(|id| as_role_id(*id))
            .collect();
        if role_ids.is_empty() {
            return Ok(Vec::new());
        }

        let mut stmt = select::<Permission>()
            .and_filter(Permission::ptype().eq("p".to_string()))
            .and_filter(Permission::v0().in_(role_ids))
            .and_filter(Permission::deleted_at().is_null());
        stmt = stmt.order_by(Permission::v1().expr(), rsbatis::Order::Asc);
        stmt = stmt.order_by(Permission::v2().expr(), rsbatis::Order::Asc);

        let rows = self
            .db
            .all::<Permission>(&stmt)
            .map_err(BizError::from_db)?;
        Ok(rows
            .iter()
            .map(|p| {
                let v0 = p.v0.clone().unwrap_or_default();
                let role_id = match v0.parse::<i64>() {
                    Ok(n) => json!(n),
                    Err(_) => json!(v0),
                };
                json!({"path": p.v1, "method": p.v2, "role_id": role_id})
            })
            .collect())
    }

    /// 用户可见菜单树：user_role → role_menu → menu，命中节点补齐祖先。
    pub fn menus(&mut self, uid: i64) -> BizResult<Vec<Value>> {
        let role_ids: Vec<String> = self
            .role_ids(uid)?
            .iter()
            .map(|id| as_role_id(*id))
            .collect();
        if role_ids.is_empty() {
            return Ok(Vec::new());
        }

        let links = self
            .db
            .all::<RoleMenu>(&select::<RoleMenu>().and_filter(RoleMenu::role_id().in_(role_ids)))
            .map_err(BizError::from_db)?;
        if links.is_empty() {
            return Ok(Vec::new());
        }
        let menu_ids: Vec<i64> = links.iter().map(|l| l.menu_id).collect();

        let all_menus = self
            .db
            .all::<Menu>(&select::<Menu>().and_filter(Menu::deleted_at().is_null()))
            .map_err(BizError::from_db)?;
        let by_id: std::collections::HashMap<i64, &Menu> =
            all_menus.iter().map(|m| (m.id, m)).collect();

        let mut wanted: std::collections::BTreeSet<i64> = menu_ids
            .iter()
            .filter(|id| by_id.contains_key(id))
            .copied()
            .collect();
        for mid in menu_ids {
            let mut current = by_id.get(&mid);
            while let Some(m) = current {
                if m.parent_id == 0 || !by_id.contains_key(&m.parent_id) {
                    break;
                }
                if !wanted.insert(m.parent_id) {
                    break;
                }
                current = by_id.get(&m.parent_id);
            }
        }

        let mut rows: Vec<&Menu> = wanted
            .iter()
            .filter_map(|id| by_id.get(id).copied())
            .collect();
        rows.sort_by_key(|m| (m.sort, m.id));
        Ok(build_tree(rows.iter().map(|m| menu_node(m)).collect()))
    }
}

/// 登录返回 / 重置密码返回的简要用户信息。
pub fn brief(user: &User) -> Value {
    json!({
        "id": user.id,
        "username": user.username,
        "nick_name": user.nick_name,
    })
}

fn menu_node(m: &Menu) -> Value {
    json!({
        "id": m.id,
        "parent_id": m.parent_id,
        "title": m.title,
        "name": m.name,
        "path": m.path,
        "component": m.component,
        "icon": m.icon,
        "hidden": m.hidden,
        "sort": m.sort,
        "keep_alive": m.keep_alive,
    })
}

impl CrudService for User {
    fn before_create(_db: &mut Session<Engine>, patch: &mut Patch) -> BizResult<()> {
        if !patch.contains_key("uuid") || patch.get("uuid").map(Value::is_null).unwrap_or(true) {
            patch.insert("uuid".to_string(), json!(new_uuid()));
        }
        Ok(())
    }

    fn before_write(_db: &mut Session<Engine>, patch: &mut Patch) -> BizResult<()> {
        // 明文密码统一在写入前加密；空字符串当作"不修改"
        if let Some(value) = patch.get("password").and_then(|v| v.as_str()) {
            if value.is_empty() {
                patch.remove("password");
            } else {
                patch.insert("password".to_string(), json!(hash_password(value)));
            }
        }
        Ok(())
    }

    fn create_from_patch(db: &mut Session<Engine>, patch: Patch) -> BizResult<Self> {
        if let Some(username) = patch.get("username").and_then(|v| v.as_str()) {
            if !username.is_empty() && username_exists(db, username, None)? {
                return Err(BizError::conflict(format!("账号 {username} 已存在")));
            }
        }
        common::create_from_patch::<Self>(db, patch)
    }

    /// 删用户时清掉绑定关系，避免脏数据。
    fn delete(db: &mut Session<Engine>, entity: &Self) -> BizResult<()> {
        db.execute(delete_stmt::<UserRole>().and_filter(UserRole::user_id().eq(entity.id)))
            .map_err(BizError::from_db)?;
        db.execute(delete_stmt::<UserDept>().and_filter(UserDept::user_id().eq(entity.id)))
            .map_err(BizError::from_db)?;
        db.execute(
            delete_stmt::<crate::common::UserGroupRel>()
                .and_filter(crate::common::UserGroupRel::user_id().eq(entity.id)),
        )
        .map_err(BizError::from_db)?;
        common::default_delete::<Self>(db, entity)
    }
}

fn username_exists(
    db: &mut Session<Engine>,
    username: &str,
    exclude: Option<i64>,
) -> BizResult<bool> {
    let mut stmt = select::<User>().and_filter(User::username().eq(username.to_string()));
    stmt = stmt.and_filter(User::deleted_at().is_null());
    if let Some(id) = exclude {
        stmt = stmt.and_filter(User::id_ne(id));
    }
    Ok(!db.fetch(&stmt).map_err(BizError::from_db)?.is_empty())
}
