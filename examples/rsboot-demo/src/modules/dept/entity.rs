//! `tb_sys_dept` 表的实体：列与 Python 版 `Dept.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::DeptVo;
use chrono::NaiveDateTime;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_dept")]
#[model(name = "Dept", vo = DeptVo, search(dept_name, full_name, dept_code), order(sort, id), unique(), status = status)]
pub struct Dept {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub tenant_id: i64,
    pub parent_id: i64,
    #[model(default = "0".to_string())]
    pub ancestors: String,
    pub dept_code: Option<String>,
    pub dept_category: Option<i64>,
    pub dept_name: String,
    pub full_name: Option<String>,
    #[model(default = 1)]
    pub sort: i64,
    #[model(default = Some("".to_string()))]
    pub remark: Option<String>,
    pub short_name: Option<String>,
    pub source: Option<String>,
    #[model(default = Some(1))]
    pub status: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
    pub is_deleted: i64,
}
