//! `Role` 服务：角色树、菜单授权、权限策略查询、删除保护。
//!
//! 与 Python 版 `RoleService` 对应：`has_children` 是冗余标记，新增/移动角色时
//! 需要顺手刷新父节点，否则前端树会一直显示"有子节点"。

use super::Role;
use crate::common::as_role_id;
use crate::common::build_tree;
use crate::common::Patch;
use crate::common::{self, CrudService};
use crate::common::{BizError, BizResult};
use crate::modules::menu::Menu;
use crate::modules::permission::Permission;
use crate::modules::role_menu::RoleMenu;
use crate::modules::user_role::UserRole;
use rsbatis::{delete as delete_stmt, select, update as update_stmt, Engine, Session};
use serde_json::{json, Value};

pub struct RoleService<'a> {
    pub db: &'a mut Session<Engine>,
}

impl<'a> RoleService<'a> {
    pub fn new(db: &'a mut Session<Engine>) -> Self {
        Self { db }
    }

    /// 角色树：按 id 升序（Python 版同样只按 id，不按 sort）。
    pub fn tree(&mut self) -> BizResult<Vec<Value>> {
        let rows = self
            .db
            .all::<Role>(&select::<Role>().and_filter(Role::deleted_at().is_null()))
            .map_err(BizError::from_db)?;
        let mut nodes: Vec<Value> = rows.iter().map(role_node).collect();
        nodes.sort_by_key(|n| n["id"].as_i64().unwrap_or(0));
        Ok(build_tree(nodes))
    }

    // ---------------- 角色 ⇄ 菜单 ----------------

    pub fn menu_ids(&mut self, role_id: i64) -> BizResult<Vec<i64>> {
        Role::get(self.db, role_id)?;
        let rows = self
            .db
            .all::<RoleMenu>(
                &select::<RoleMenu>().and_filter(RoleMenu::role_id().eq(as_role_id(role_id))),
            )
            .map_err(BizError::from_db)?;
        Ok(rows.iter().map(|r| r.menu_id).collect())
    }

    pub fn bind_menus(&mut self, role_id: i64, menu_ids: Vec<i64>) -> BizResult<()> {
        Role::get(self.db, role_id)?;
        let rid = as_role_id(role_id);
        self.db
            .execute(delete_stmt::<RoleMenu>().and_filter(RoleMenu::role_id().eq(rid.clone())))
            .map_err(BizError::from_db)?;
        for mid in &menu_ids {
            self.db
                .insert(&RoleMenu {
                    id: 0,
                    role_id: rid.clone(),
                    menu_id: *mid,
                })
                .map_err(BizError::from_db)?;
        }
        Ok(())
    }

    /// 角色已授权菜单树（只含授权节点本身，不补祖先，与 Python 版一致）。
    pub fn menus(&mut self, role_id: i64) -> BizResult<Vec<Value>> {
        let ids = self.menu_ids(role_id)?;
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let rows = self
            .db
            .all::<Menu>(
                &select::<Menu>()
                    .and_filter(Menu::id().in_(ids))
                    .and_filter(Menu::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)?;
        let mut nodes: Vec<(i64, i64, Value)> = rows
            .iter()
            .map(|m| {
                (
                    m.sort,
                    m.id,
                    json!({"id": m.id, "parent_id": m.parent_id, "title": m.title, "path": m.path}),
                )
            })
            .collect();
        nodes.sort_by_key(|(sort, id, _)| (*sort, *id));
        Ok(build_tree(nodes.into_iter().map(|(_, _, v)| v).collect()))
    }

    // ---------------- 角色 ⇄ 权限策略 ----------------

    pub fn permissions(&mut self, role_id: i64) -> BizResult<Vec<Value>> {
        Role::get(self.db, role_id)?;
        let rows = self
            .db
            .all::<Permission>(
                &select::<Permission>()
                    .and_filter(Permission::ptype().eq("p".to_string()))
                    .and_filter(Permission::v0().eq(as_role_id(role_id)))
                    .and_filter(Permission::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)?;
        Ok(rows
            .iter()
            .map(|p| json!({"id": p.id, "path": p.v1, "method": p.v2}))
            .collect())
    }
}

fn role_node(r: &Role) -> Value {
    json!({
        "id": r.id,
        "parent_id": r.parent_id,
        "role_name": r.role_name,
        "default_router": r.default_router,
        "has_children": r.has_children,
    })
}

/// 父节点的 `has_children` 按"是否还有未删除子角色"实时算，不做增量加减。
fn touch_parent(db: &mut Session<Engine>, parent_id: i64) -> BizResult<()> {
    if parent_id == 0 {
        return Ok(());
    }
    let Some(parent) = db
        .one::<Role>(&select::<Role>().and_filter(Role::id().eq(parent_id)))
        .map_err(BizError::from_db)?
    else {
        return Ok(());
    };
    let has_child = !db
        .fetch(
            select::<Role>()
                .and_filter(Role::parent_id().eq(parent_id))
                .and_filter(Role::deleted_at().is_null()),
        )
        .map_err(BizError::from_db)?
        .is_empty();

    db.execute(
        update_stmt::<Role>()
            .set(Role::has_children(), if has_child { 1i64 } else { 0i64 })
            .and_filter(Role::id().eq(parent.id)),
    )
    .map_err(BizError::from_db)?;
    Ok(())
}

impl CrudService for Role {
    fn before_write(_db: &mut Session<Engine>, patch: &mut Patch) -> BizResult<()> {
        if patch.get("parent_id").map(Value::is_null).unwrap_or(true) {
            patch.insert("parent_id".to_string(), json!(0));
        }
        Ok(())
    }

    fn after_create(db: &mut Session<Engine>, entity: &mut Self) -> BizResult<()> {
        touch_parent(db, entity.parent_id)
    }

    fn update_from_patch(db: &mut Session<Engine>, id: i64, patch: Patch) -> BizResult<Self> {
        let old_parent = Role::get(db, id)?.parent_id;
        let role = common::update_from_patch::<Self>(db, id, patch)?;
        if old_parent != role.parent_id {
            touch_parent(db, old_parent)?;
            touch_parent(db, role.parent_id)?;
        }
        Ok(role)
    }

    fn delete(db: &mut Session<Engine>, entity: &Self) -> BizResult<()> {
        let used = !db
            .fetch(select::<UserRole>().and_filter(UserRole::role_id().eq(entity.id)))
            .map_err(BizError::from_db)?
            .is_empty();
        if used {
            return Err(BizError::conflict(format!(
                "角色 {} 仍被用户占用，无法删除",
                entity.role_name
            )));
        }

        let has_child = !db
            .fetch(
                select::<Role>()
                    .and_filter(Role::parent_id().eq(entity.id))
                    .and_filter(Role::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)?
            .is_empty();
        if has_child {
            return Err(BizError::conflict("该角色下还有子角色，请先处理子角色"));
        }

        db.execute(
            delete_stmt::<RoleMenu>().and_filter(RoleMenu::role_id().eq(as_role_id(entity.id))),
        )
        .map_err(BizError::from_db)?;

        common::default_delete::<Self>(db, entity)?;
        touch_parent(db, entity.parent_id)
    }
}
