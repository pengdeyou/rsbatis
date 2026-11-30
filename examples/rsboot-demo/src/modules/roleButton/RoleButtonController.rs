//! `RoleButton` 控制器：标准 CRUD。

use super::RoleButton;
use super::RoleButtonCreateDto;
use super::RoleButtonUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct RoleButtonController;

impl RoleButtonController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<RoleButton, RoleButtonCreateDto, RoleButtonUpdateDto>(
            "/api/role-button",
            "role_button",
            router,
        )
    }
}
