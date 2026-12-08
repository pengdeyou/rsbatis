//! `tb_sys_menu` 表的实体：列与 Python 版 `Menu.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::MenuVo;
use chrono::NaiveDateTime;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_menu")]
#[model(name = "Menu", vo = MenuVo, search(title, name, path), order(sort, id), unique())]
pub struct Menu {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub menu_level: i64,
    pub parent_id: i64,
    pub module_id: Option<i64>,
    pub path: Option<String>,
    pub name: Option<String>,
    pub hidden: i64,
    pub component: Option<String>,
    #[model(default = 1)]
    pub sort: i64,
    #[model(default = Some("".to_string()))]
    pub active_name: Option<String>,
    pub keep_alive: i64,
    pub default_menu: i64,
    pub title: Option<String>,
    pub icon: Option<String>,
    pub close_tab: i64,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
}
