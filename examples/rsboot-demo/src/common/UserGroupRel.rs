//! `UserGroupRel`：用户组关系表实体，与 `tb_sys_user_group_rel` 对应。
//!
//! Python 版把这些表放在 `common/relations.py` 里：`userGroup` 的用户关系表
//! 与用户组表同名但不是同一张表（`tb_sys_user_group_rel`），也没有自己的 CRUD
//! 模块，只在 `UserGroupService` 里读写。

use rsbatis::{Entity, FromRow};
use serde::{Deserialize, Serialize};

/// 用户 ↔ 用户组。
#[derive(Entity, FromRow, Clone, Debug, Default, Serialize, Deserialize)]
#[rsbatis(table = "tb_sys_user_group_rel")]
pub struct UserGroupRel {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub user_id: i64,
    pub group_id: i64,
}

/// 角色 / 模块 id 在关系表里统一存字符串形态（`888`）。
///
/// 对应 Python 版 `as_role_id`：数字转成规范十进制字符串，非数字原样返回。
pub fn as_role_id(value: i64) -> String {
    value.to_string()
}

/// 同上，但入参已经是字符串（来自 JSON / 查询串时用）。
pub fn as_role_id_str(value: &str) -> String {
    match value.trim().parse::<i64>() {
        Ok(n) => n.to_string(),
        Err(_) => value.to_string(),
    }
}
