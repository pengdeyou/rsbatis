//! `tb_sys_dict_data` 表的实体：列与 Python 版 `DictData.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::DictDataVo;
use chrono::NaiveDateTime;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_dict_data")]
#[model(name = "DictData", vo = DictDataVo, search(label), order(id), unique(), status = status)]
pub struct DictData {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub label: String,
    pub value: String,
    pub extend: Option<String>,
    #[model(default = 1)]
    pub status: i64,
    #[model(default = 1)]
    pub sort: i64,
    pub dict_type_id: i64,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
}
