//! `tb_sys_org` 表的实体：列与 Python 版 `Org.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::OrgVo;
use chrono::NaiveDateTime;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_org")]
#[model(name = "Org", vo = OrgVo, search(org_name, org_code), order(id), unique(), status = status)]
pub struct Org {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub tenant_id: i64,
    pub category: Option<i64>,
    pub org_code: Option<String>,
    pub org_name: Option<String>,
    pub sort: Option<i64>,
    pub remark: Option<String>,
    pub created_by: Option<i64>,
    pub create_dept: Option<i64>,
    pub updated_by: Option<i64>,
    #[model(default = 1)]
    pub status: i64,
    pub short_name: Option<String>,
    pub source: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
    pub is_deleted: i64,
}
