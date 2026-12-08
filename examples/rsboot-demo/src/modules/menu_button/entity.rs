//! `tb_sys_menu_button` 表的实体：列与 Python 版 `MenuButton.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::MenuButtonVo;
use chrono::NaiveDateTime;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_menu_button")]
#[model(name = "MenuButton", vo = MenuButtonVo, search(name), order(id), unique())]
pub struct MenuButton {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub menu_id: i64,
    pub name: String,
    #[rsbatis(column = "desc")]
    #[model(json = "description", filter = "desc")]
    pub description: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
}
