//! `Notice` 控制器：9 个标准端点由 `controller::crud` 统一装配。

use super::Notice;
use super::NoticeCreateDto;
use super::NoticeUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct NoticeController;

impl NoticeController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<Notice, NoticeCreateDto, NoticeUpdateDto>("/api/notice", "notice", router)
    }
}
