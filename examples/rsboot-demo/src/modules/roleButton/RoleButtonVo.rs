use super::RoleButton;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = RoleButton)]
pub struct RoleButtonVo {
    pub id: i64,
    pub role_id: String,
    pub button_id: i64,
}
