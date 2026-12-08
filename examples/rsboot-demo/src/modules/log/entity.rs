//! `tb_sys_operation_log` 表的实体：列与 Python 版 `OperationLog.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::OperationLogVo;
use chrono::NaiveDateTime;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_operation_log")]
#[model(name = "OperationLog", vo = OperationLogVo, search(path, method), order(id), unique(), status = status)]
pub struct OperationLog {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub ip: Option<String>,
    pub method: Option<String>,
    pub path: Option<String>,
    pub status: Option<i64>,
    pub latency: Option<i64>,
    pub agent: Option<String>,
    pub error_message: Option<String>,
    pub body: Option<String>,
    pub resp: Option<String>,
    pub user_id: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
}
