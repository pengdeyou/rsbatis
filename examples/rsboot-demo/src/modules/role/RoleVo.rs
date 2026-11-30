//! `Role` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::Role;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = Role)]
pub struct RoleVo {
    pub id: i64,
    pub role_name: String,
    pub parent_id: i64,
    pub has_children: i64,
    pub default_router: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
