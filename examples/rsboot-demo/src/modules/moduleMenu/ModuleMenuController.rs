//! `ModuleMenu` 控制器：标准 CRUD。

use super::ModuleMenu;
use super::ModuleMenuCreateDto;
use super::ModuleMenuUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct ModuleMenuController;

impl ModuleMenuController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<ModuleMenu, ModuleMenuCreateDto, ModuleMenuUpdateDto>(
            "/api/module-menu",
            "module_menu",
            router,
        )
    }
}
