//! `Config` 控制器：9 个标准端点由 `controller::crud` 统一装配。

use super::Config;
use super::ConfigCreateDto;
use super::ConfigUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct ConfigController;

impl ConfigController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<Config, ConfigCreateDto, ConfigUpdateDto>("/api/config", "config", router)
    }
}
