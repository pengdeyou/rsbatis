//! `RoleMenu` 控制器：标准 CRUD。

use super::RoleMenu;
use super::RoleMenuCreateDto;
use super::RoleMenuUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct RoleMenuController;

impl RoleMenuController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<RoleMenu, RoleMenuCreateDto, RoleMenuUpdateDto>(
            "/api/role-menu",
            "role_menu",
            router,
        )
    }
}
