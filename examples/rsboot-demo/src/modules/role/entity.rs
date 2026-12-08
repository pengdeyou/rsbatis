//! `tb_sys_role` 表的实体：列与 Python 版 `Role.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::RoleVo;
use chrono::NaiveDateTime;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_role")]
#[model(name = "Role", vo = RoleVo, search(role_name), order(id), unique())]
pub struct Role {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub has_children: i64,
    pub role_name: String,
    pub parent_id: i64,
    #[model(default = Some("home_index".to_string()))]
    pub default_router: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
}
