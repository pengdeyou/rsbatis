//! `MenuButton` 控制器：9 个标准端点由 `controller::crud` 统一装配。

use super::MenuButton;
use super::MenuButtonCreateDto;
use super::MenuButtonUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct MenuButtonController;

impl MenuButtonController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<MenuButton, MenuButtonCreateDto, MenuButtonUpdateDto>(
            "/api/menu-button",
            "menuButton",
            router,
        )
    }
}
