//! `DictData` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::DictData;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = DictData)]
pub struct DictDataVo {
    pub id: i64,
    pub label: String,
    pub value: String,
    pub extend: Option<String>,
    pub status: i64,
    pub sort: i64,
    pub dict_type_id: i64,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
