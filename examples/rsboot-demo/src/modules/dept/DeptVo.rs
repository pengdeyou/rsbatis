//! `Dept` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::Dept;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = Dept)]
pub struct DeptVo {
    pub id: i64,
    pub tenant_id: i64,
    pub parent_id: i64,
    pub ancestors: String,
    pub dept_name: String,
    pub dept_code: Option<String>,
    pub dept_category: Option<i64>,
    pub full_name: Option<String>,
    pub short_name: Option<String>,
    pub source: Option<String>,
    pub sort: i64,
    pub remark: Option<String>,
    pub status: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
