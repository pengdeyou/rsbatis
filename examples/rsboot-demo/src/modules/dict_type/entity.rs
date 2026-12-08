//! `tb_sys_dict_type` 表的实体：列与 Python 版 `DictType.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::DictTypeVo;
use chrono::NaiveDateTime;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_dict_type")]
#[model(name = "DictType", vo = DictTypeVo, search(name, param_type), order(id), unique(), status = status)]
pub struct DictType {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub name: String,
    #[rsbatis(column = "type")]
    #[model(json = "type")]
    pub param_type: String,
    #[model(default = 1)]
    pub status: i64,
    #[rsbatis(column = "desc")]
    #[model(json = "description", filter = "desc")]
    pub description: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
}
