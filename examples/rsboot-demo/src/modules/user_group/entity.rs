//! `tb_sys_user_group` 表的实体：列与 Python 版 `UserGroup.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::UserGroupVo;
use chrono::NaiveDateTime;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_user_group")]
#[model(name = "UserGroup", vo = UserGroupVo, search(group_name, group_code, remark), order(sort, id), unique(group_code), status = status)]
pub struct UserGroup {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub parent_id: i64,
    pub group_code: Option<String>,
    pub group_name: String,
    #[model(default = 1)]
    pub sort: i64,
    #[model(default = Some(1))]
    pub status: Option<i64>,
    #[model(default = Some("".to_string()))]
    pub remark: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
    pub is_deleted: i64,
}
