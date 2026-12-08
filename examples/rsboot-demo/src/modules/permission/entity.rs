//! `tb_sys_permission` 表的实体：列与 Python 版 `Permission.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::PermissionVo;
use chrono::NaiveDateTime;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_permission")]
#[model(name = "Permission", vo = PermissionVo, search(v1, v0), order(v1, v2), unique())]
pub struct Permission {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    #[model(default = "p".to_string())]
    pub ptype: String,
    pub v0: Option<String>,
    pub v1: Option<String>,
    pub v2: Option<String>,
    #[model(default = Some("".to_string()))]
    pub v3: Option<String>,
    #[model(default = Some("".to_string()))]
    pub v4: Option<String>,
    #[model(default = Some("".to_string()))]
    pub v5: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
}
