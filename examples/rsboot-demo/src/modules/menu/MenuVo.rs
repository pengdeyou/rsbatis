//! `Menu` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::Menu;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = Menu)]
pub struct MenuVo {
    pub id: i64,
    pub parent_id: i64,
    pub module_id: Option<i64>,
    pub menu_level: i64,
    pub title: Option<String>,
    pub path: Option<String>,
    pub name: Option<String>,
    pub component: Option<String>,
    pub icon: Option<String>,
    pub hidden: i64,
    pub sort: i64,
    pub active_name: Option<String>,
    pub keep_alive: i64,
    pub default_menu: i64,
    pub close_tab: i64,
    pub created_at: Option<NaiveDateTime>,
}
