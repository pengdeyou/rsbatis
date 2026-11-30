//! `OperationLog` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::OperationLog;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = OperationLog)]
pub struct OperationLogVo {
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
}
