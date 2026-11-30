use super::UserRole;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = UserRole)]
pub struct UserRoleVo {
    pub id: i64,
    pub user_id: i64,
    pub role_id: i64,
}
