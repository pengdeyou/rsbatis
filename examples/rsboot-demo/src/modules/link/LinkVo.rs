//! `Link` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::Link;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = Link)]
pub struct LinkVo {
    pub id: i64,
    pub tenant_id: String,
    pub code: Option<String>,
    pub url: Option<String>,
    pub name: Option<String>,
    pub source: Option<String>,
    pub sort: Option<i64>,
    pub remark: Option<String>,
    pub created_by: Option<i64>,
    pub create_dept: Option<i64>,
    pub updated_by: Option<i64>,
    pub status: i64,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
