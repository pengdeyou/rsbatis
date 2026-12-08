//! `tb_sys_role_button` 关系表实体（对应 Python `common/relations.py` 里的 Table 定义）。
//!
//! 关系表没有时间列、没有软删除：绑定时先清空再批量写入，解绑就是物理删除。

use super::RoleButtonVo;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_role_button")]
#[model(name = "RoleButton", vo = RoleButtonVo, search(), order(id), unique())]
pub struct RoleButton {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub role_id: String,
    pub button_id: i64,
}
