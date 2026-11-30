//! `Menu` 服务：菜单树（可按模块过滤）、子菜单、删除保护。
//!
//! 与 Python 版 `MenuService` 对齐：树按 `(sort, id)` 升序排列，父节点缺失时按根处理。

use super::Menu;
use crate::common::build_tree;
use crate::common::{self, CrudService};
use crate::common::{BizError, BizResult};
use rsbatis::{select, Engine, Session};
use serde_json::{json, Value};

pub struct MenuService<'a> {
    pub db: &'a mut Session<Engine>,
}

impl<'a> MenuService<'a> {
    pub fn new(db: &'a mut Session<Engine>) -> Self {
        Self { db }
    }

    /// 菜单树；`module_id` 有值时只取该模块下的菜单，再在内存里拼树。
    pub fn tree(&mut self, module_id: Option<i64>) -> BizResult<Vec<Value>> {
        let mut stmt = select::<Menu>().and_filter(Menu::deleted_at().is_null());
        if let Some(mid) = module_id {
            stmt = stmt.and_filter(Menu::module_id().eq(mid));
        }
        let mut rows = self.db.all::<Menu>(&stmt).map_err(BizError::from_db)?;
        rows.sort_by_key(|m| (m.sort, m.id));
        Ok(build_tree(rows.iter().map(menu_node).collect()))
    }

    pub fn children(&mut self, parent_id: i64) -> BizResult<Vec<Menu>> {
        self.db
            .all::<Menu>(
                &select::<Menu>()
                    .and_filter(Menu::parent_id().eq(parent_id))
                    .and_filter(Menu::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)
    }
}

fn menu_node(m: &Menu) -> Value {
    json!({
        "id": m.id,
        "parent_id": m.parent_id,
        "menu_level": m.menu_level,
        "title": m.title,
        "name": m.name,
        "path": m.path,
        "component": m.component,
        "icon": m.icon,
        "hidden": m.hidden,
        "sort": m.sort,
        "keep_alive": m.keep_alive,
        "default_menu": m.default_menu,
        "close_tab": m.close_tab,
        "module_id": m.module_id,
    })
}

impl CrudService for Menu {
    fn delete(db: &mut Session<Engine>, entity: &Self) -> BizResult<()> {
        let has_child = !db
            .fetch(
                select::<Menu>()
                    .and_filter(Menu::parent_id().eq(entity.id))
                    .and_filter(Menu::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)?
            .is_empty();
        if has_child {
            return Err(BizError::conflict("该菜单下还有子菜单，请先删除子菜单"));
        }
        common::default_delete::<Self>(db, entity)
    }
}
