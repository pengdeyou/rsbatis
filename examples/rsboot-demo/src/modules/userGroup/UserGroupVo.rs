//! `UserGroup` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::UserGroup;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = UserGroup)]
pub struct UserGroupVo {
    pub id: i64,
    pub parent_id: i64,
    pub group_code: Option<String>,
    pub group_name: String,
    pub sort: i64,
    pub status: Option<i64>,
    pub remark: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
