//! `UserRole` 控制器：标准 CRUD。

use super::UserRole;
use super::UserRoleCreateDto;
use super::UserRoleUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct UserRoleController;

impl UserRoleController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<UserRole, UserRoleCreateDto, UserRoleUpdateDto>(
            "/api/user-role",
            "user_role",
            router,
        )
    }
}
