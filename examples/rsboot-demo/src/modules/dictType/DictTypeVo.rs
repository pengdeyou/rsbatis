//! `DictType` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::DictType;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = DictType)]
pub struct DictTypeVo {
    pub id: i64,
    pub name: String,
    #[serde(rename = "type")]
    pub param_type: String,
    pub status: i64,
    pub description: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
