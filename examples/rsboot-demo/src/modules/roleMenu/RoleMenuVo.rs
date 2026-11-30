use super::RoleMenu;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = RoleMenu)]
pub struct RoleMenuVo {
    pub id: i64,
    pub role_id: String,
    pub menu_id: i64,
}
