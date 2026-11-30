//! `Link` 控制器：9 个标准端点由 `controller::crud` 统一装配。

use super::Link;
use super::LinkCreateDto;
use super::LinkUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct LinkController;

impl LinkController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<Link, LinkCreateDto, LinkUpdateDto>("/api/link", "link", router)
    }
}
