//! `UserDept` 控制器：标准 CRUD。

use super::UserDept;
use super::UserDeptCreateDto;
use super::UserDeptUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct UserDeptController;

impl UserDeptController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<UserDept, UserDeptCreateDto, UserDeptUpdateDto>(
            "/api/user-dept",
            "user_dept",
            router,
        )
    }
}
