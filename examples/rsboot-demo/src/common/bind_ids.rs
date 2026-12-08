//! `BindIds`：绑定关系入参，角色 ↔ 菜单、用户 ↔ 角色/部门/用户组共用。

use serde::Deserialize;

/// 绑定关系入参：角色 ↔ 菜单、用户 ↔ 角色/部门/用户组都用它。
#[derive(Debug, Clone, Deserialize)]
pub struct BindIds {
    #[serde(default)]
    pub ids: Vec<i64>,
}
