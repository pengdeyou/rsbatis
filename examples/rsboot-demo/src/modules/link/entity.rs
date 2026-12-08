//! `tb_sys_link` 表的实体：列与 Python 版 `Link.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::LinkVo;
use chrono::NaiveDateTime;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_link")]
#[model(name = "Link", vo = LinkVo, search(name, url), order(id), unique(), status = status)]
pub struct Link {
    #[rsbatis(primary_key, snowflake)]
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
    #[model(default = 1)]
    pub status: i64,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
    pub is_deleted: i64,
}
