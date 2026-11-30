//! `tb_sys_menu_param` 表的实体：列与 Python 版 `MenuParam.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::MenuParamVo;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_menu_param")]
#[model(name = "MenuParam", vo = MenuParamVo, search(name), order(id), unique())]
pub struct MenuParam {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub menu_id: i64,
    pub name: String,
    pub value: Option<String>,
    #[rsbatis(column = "type")]
    #[model(json = "type")]
    pub param_type: Option<String>,
}
