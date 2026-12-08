//! `Notice` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::Notice;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = Notice)]
pub struct NoticeVo {
    pub id: i64,
    pub tenant_id: String,
    pub title: Option<String>,
    pub category: Option<i64>,
    pub release_time: Option<NaiveDateTime>,
    pub contact: Option<String>,
    pub content: Option<String>,
    pub created_by: Option<i64>,
    pub create_dept: Option<i64>,
    pub updated_by: Option<i64>,
    pub status: i64,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
