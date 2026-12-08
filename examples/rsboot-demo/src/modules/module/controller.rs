//! `Module` 控制器：9 个标准端点由 `controller::crud` 统一装配。

use super::Module;
use super::ModuleCreateDto;
use super::ModuleUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct ModuleController;

impl ModuleController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<Module, ModuleCreateDto, ModuleUpdateDto>("/api/module", "module", router)
    }
}
