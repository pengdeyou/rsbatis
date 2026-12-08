use super::UserDept;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = UserDept)]
pub struct UserDeptVo {
    pub id: i64,
    pub user_id: i64,
    pub dept_id: i64,
}
