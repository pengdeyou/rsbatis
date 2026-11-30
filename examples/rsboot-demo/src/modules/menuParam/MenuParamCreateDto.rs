//! `MenuParamCreateDto`：`MenuParam` 的新增入参。
//!
//! 可选字段带 `skip_serializing_if`：不传的字段不会进补丁。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MenuParamCreateDto {
    pub menu_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(rename = "type")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param_type: Option<String>,
}
