//! `tb_sys_user_role` 关系表实体（对应 Python `common/relations.py` 里的 Table 定义）。
//!
//! 关系表没有时间列、没有软删除：绑定时先清空再批量写入，解绑就是物理删除。

use super::UserRoleVo;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_user_role")]
#[model(name = "UserRole", vo = UserRoleVo, search(), order(id), unique())]
pub struct UserRole {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub user_id: i64,
    pub role_id: i64,
}
