//! `UserGroup` 服务：用户组树、成员绑定（覆盖式 + 增量式）、移动、删除保护。
//!
//! 成员关系落在 `tb_sys_user_group_rel`（`UserGroupRel`，见 `common/relations.rs`），
//! 与 Python 版 `UserGroupService` 一样：覆盖绑定先清空再批量写入，单个增删走幂等口径。

use super::UserGroup;
use crate::common::build_tree;
use crate::common::UserGroupRel;
use crate::common::{self, CrudService};
use crate::common::{BizError, BizResult};
use crate::modules::user::User;
use rsbatis::{delete as delete_stmt, select, Engine, Session};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};

pub struct UserGroupService<'a> {
    pub db: &'a mut Session<Engine>,
}

impl<'a> UserGroupService<'a> {
    pub fn new(db: &'a mut Session<Engine>) -> Self {
        Self { db }
    }

    pub fn tree(&mut self) -> BizResult<Vec<Value>> {
        let mut rows = self.active_groups()?;
        rows.sort_by_key(|g| (g.sort, g.id));
        Ok(build_tree(rows.iter().map(group_node).collect()))
    }

    pub fn children(&mut self, parent_id: i64) -> BizResult<Vec<UserGroup>> {
        self.db
            .all::<UserGroup>(
                &select::<UserGroup>()
                    .and_filter(UserGroup::parent_id().eq(parent_id))
                    .and_filter(UserGroup::is_deleted().eq(0i64))
                    .and_filter(UserGroup::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)
    }

    // ---------------- 成员 ----------------

    /// 用户组下的成员（等价 Python 版的 JOIN tb_sys_user，排除已软删用户）。
    pub fn users_of(&mut self, gid: i64) -> BizResult<Vec<Value>> {
        UserGroup::get(self.db, gid)?;
        let links = self
            .db
            .all::<UserGroupRel>(
                &select::<UserGroupRel>().and_filter(UserGroupRel::group_id().eq(gid)),
            )
            .map_err(BizError::from_db)?;
        if links.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<i64> = links.iter().map(|l| l.user_id).collect();
        let mut users = self
            .db
            .all::<User>(
                &select::<User>()
                    .and_filter(User::id().in_(ids))
                    .and_filter(User::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)?;
        users.sort_by_key(|u| u.id);
        Ok(users
            .iter()
            .map(|u| {
                json!({"id": u.id, "username": u.username, "nick_name": u.nick_name, "enable": u.enable})
            })
            .collect())
    }

    /// 覆盖式绑定成员：先校验用户都存在，再清空旧关系批量写入。
    pub fn bind_users(&mut self, gid: i64, user_ids: Vec<i64>) -> BizResult<()> {
        let group = UserGroup::get(self.db, gid)?;
        if !user_ids.is_empty() {
            let found: Vec<i64> = self
                .db
                .all::<User>(&select::<User>().and_filter(User::id().in_(user_ids.clone())))
                .map_err(BizError::from_db)?
                .iter()
                .map(|u| u.id)
                .collect();
            let missing: Vec<String> = user_ids
                .iter()
                .filter(|id| !found.contains(id))
                .map(|id| id.to_string())
                .collect();
            if !missing.is_empty() {
                return Err(BizError::not_found(format!(
                    "用户不存在: {}",
                    missing.join(", ")
                )));
            }
        }

        self.db
            .execute(
                delete_stmt::<UserGroupRel>().and_filter(UserGroupRel::group_id().eq(group.id)),
            )
            .map_err(BizError::from_db)?;
        for uid in &user_ids {
            self.db
                .insert(&UserGroupRel {
                    id: 0,
                    user_id: *uid,
                    group_id: group.id,
                })
                .map_err(BizError::from_db)?;
        }
        Ok(())
    }

    /// 加入成员；已在组内幂等返回 `false`。
    pub fn add_user(&mut self, gid: i64, uid: i64) -> BizResult<bool> {
        let group = UserGroup::get(self.db, gid)?;
        let user = User::get(self.db, uid)?;
        if self.rel_id(group.id, user.id)?.is_some() {
            return Ok(false);
        }
        self.db
            .insert(&UserGroupRel {
                id: 0,
                user_id: user.id,
                group_id: group.id,
            })
            .map_err(BizError::from_db)?;
        Ok(true)
    }

    pub fn remove_user(&mut self, gid: i64, uid: i64) -> BizResult<()> {
        let group = UserGroup::get(self.db, gid)?;
        let Some(rel_id) = self.rel_id(group.id, uid)? else {
            return Err(BizError::not_found(format!("用户 id={uid} 不在该用户组内")));
        };
        self.db
            .execute(delete_stmt::<UserGroupRel>().and_filter(UserGroupRel::id().eq(rel_id)))
            .map_err(BizError::from_db)?;
        Ok(())
    }

    fn rel_id(&mut self, gid: i64, uid: i64) -> BizResult<Option<i64>> {
        let rows = self
            .db
            .all::<UserGroupRel>(
                &select::<UserGroupRel>()
                    .and_filter(UserGroupRel::group_id().eq(gid))
                    .and_filter(UserGroupRel::user_id().eq(uid)),
            )
            .map_err(BizError::from_db)?;
        Ok(rows.first().map(|r| r.id))
    }

    // ---------------- 移动 ----------------

    pub fn move_to(&mut self, gid: i64, new_parent_id: i64) -> BizResult<UserGroup> {
        let mut group = UserGroup::get(self.db, gid)?;
        if new_parent_id != 0 {
            if new_parent_id == group.id {
                return Err(BizError::conflict("不能把用户组挂到自己下面"));
            }
            UserGroup::get(self.db, new_parent_id)?;
            if self.descendant_ids(group.id)?.contains(&new_parent_id) {
                return Err(BizError::conflict("不能把用户组移动到它自己的子孙节点下"));
            }
        }
        group.parent_id = new_parent_id;
        self.db.save(&group).map_err(BizError::from_db)?;
        Ok(group)
    }

    /// BFS 收集子孙 id（表里没有 ancestors 冗余列，只能按 parent_id 逐层展开）。
    fn descendant_ids(&mut self, gid: i64) -> BizResult<HashSet<i64>> {
        let rows = self.active_groups()?;
        let mut by_parent: HashMap<i64, Vec<i64>> = HashMap::new();
        for row in rows {
            by_parent.entry(row.parent_id).or_default().push(row.id);
        }

        let mut result = HashSet::new();
        let mut queue: VecDeque<i64> = VecDeque::from([gid]);
        while let Some(current) = queue.pop_front() {
            for child in by_parent.get(&current).cloned().unwrap_or_default() {
                if result.insert(child) {
                    queue.push_back(child);
                }
            }
        }
        Ok(result)
    }

    fn active_groups(&mut self) -> BizResult<Vec<UserGroup>> {
        self.db
            .all::<UserGroup>(
                &select::<UserGroup>()
                    .and_filter(UserGroup::is_deleted().eq(0i64))
                    .and_filter(UserGroup::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)
    }
}

fn group_node(g: &UserGroup) -> Value {
    json!({
        "id": g.id,
        "parent_id": g.parent_id,
        "group_code": g.group_code,
        "group_name": g.group_name,
        "sort": g.sort,
        "status": g.status,
    })
}

impl CrudService for UserGroup {
    fn delete(db: &mut Session<Engine>, entity: &Self) -> BizResult<()> {
        let has_child = !db
            .fetch(
                select::<UserGroup>()
                    .and_filter(UserGroup::parent_id().eq(entity.id))
                    .and_filter(UserGroup::is_deleted().eq(0i64)),
            )
            .map_err(BizError::from_db)?
            .is_empty();
        if has_child {
            return Err(BizError::conflict(
                "该用户组下还有子用户组，请先删除子用户组",
            ));
        }

        let has_member = !db
            .fetch(select::<UserGroupRel>().and_filter(UserGroupRel::group_id().eq(entity.id)))
            .map_err(BizError::from_db)?
            .is_empty();
        if has_member {
            return Err(BizError::conflict("该用户组仍有成员，请先解绑成员"));
        }

        common::default_delete::<Self>(db, entity)
    }
}
