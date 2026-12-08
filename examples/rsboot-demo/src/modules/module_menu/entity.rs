//! `tb_sys_module_menu` 关系表实体（对应 Python `common/relations.py` 里的 Table 定义）。
//!
//! 关系表没有时间列、没有软删除：绑定时先清空再批量写入，解绑就是物理删除。

use super::ModuleMenuVo;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_module_menu")]
#[model(name = "ModuleMenu", vo = ModuleMenuVo, search(), order(id), unique())]
pub struct ModuleMenu {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub module_id: String,
    pub menu_id: i64,
}
