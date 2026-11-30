//! `UserRoleCreateDto`：`UserRole` 的新增入参。
//!
//! 可选字段带 `skip_serializing_if`：不传的字段不会进补丁。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UserRoleCreateDto {
    pub user_id: i64,
    pub role_id: i64,
}
