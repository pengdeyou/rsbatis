//! `Config` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::Config;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = Config)]
pub struct ConfigVo {
    pub id: i64,
    pub tenant_id: i64,
    pub config_key: String,
    pub config_value: Option<String>,
    pub config_type: Option<String>,
    pub remark: Option<String>,
    pub status: i64,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
