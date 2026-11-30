//! `MenuParam` 控制器：9 个标准端点由 `controller::crud` 统一装配。

use super::MenuParam;
use super::MenuParamCreateDto;
use super::MenuParamUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct MenuParamController;

impl MenuParamController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<MenuParam, MenuParamCreateDto, MenuParamUpdateDto>(
            "/api/menu-param",
            "menuParam",
            router,
        )
    }
}
