//! `RoleButtonCreateDto`：`RoleButton` 的新增入参。
//!
//! 可选字段带 `skip_serializing_if`：不传的字段不会进补丁。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RoleButtonCreateDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role_id: Option<Option<String>>,
    pub button_id: i64,
}
