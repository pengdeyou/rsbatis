//! `tb_sys_tenant` 表的实体：列与 Python 版 `Tenant.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::TenantVo;
use chrono::NaiveDateTime;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_tenant")]
#[model(name = "Tenant", vo = TenantVo, search(tenant_name, linkman), order(id), unique(), status = status)]
pub struct Tenant {
    #[rsbatis(primary_key, snowflake)]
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
    #[model(default = 1)]
    pub status: i64,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
    pub is_deleted: i64,
}
