//! `tb_sys_user_dept` 关系表实体（对应 Python `common/relations.py` 里的 Table 定义）。
//!
//! 关系表没有时间列、没有软删除：绑定时先清空再批量写入，解绑就是物理删除。

use super::UserDeptVo;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_user_dept")]
#[model(name = "UserDept", vo = UserDeptVo, search(), order(id), unique())]
pub struct UserDept {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub user_id: i64,
    pub dept_id: i64,
}
