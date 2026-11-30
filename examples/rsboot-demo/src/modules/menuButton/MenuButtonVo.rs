//! `MenuButton` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::MenuButton;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = MenuButton)]
pub struct MenuButtonVo {
    pub id: i64,
    pub menu_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
