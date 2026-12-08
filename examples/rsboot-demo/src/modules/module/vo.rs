//! `Module` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::Module;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = Module)]
pub struct ModuleVo {
    pub id: i64,
    pub tenant_id: i64,
    pub module_code: String,
    pub short_name: Option<String>,
    pub module_name: Option<String>,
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
