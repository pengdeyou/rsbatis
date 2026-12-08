//! `App` 控制器：9 个标准端点由 `controller::crud` 统一装配。

use super::App;
use super::AppCreateDto;
use super::AppUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct AppController;

impl AppController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<App, AppCreateDto, AppUpdateDto>("/api/app", "app", router)
    }
}
