//! `Tenant` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::Tenant;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = Tenant)]
pub struct TenantVo {
    pub id: i64,
    pub tenant_id: String,
    pub tenant_name: Option<String>,
    pub domain: Option<String>,
    pub background_url: Option<String>,
    pub linkman: Option<String>,
    pub contact_number: Option<String>,
    pub address: Option<String>,
    pub account_number: Option<i64>,
    pub expire_time: Option<NaiveDateTime>,
    pub datasource_id: Option<i64>,
    pub license_key: Option<String>,
    pub created_by: Option<i64>,
    pub create_dept: Option<i64>,
    pub updated_by: Option<i64>,
    pub status: i64,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
