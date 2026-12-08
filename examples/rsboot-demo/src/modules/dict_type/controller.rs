//! `DictType` 控制器：9 个标准端点由 `controller::crud` 统一装配。

use super::DictType;
use super::DictTypeCreateDto;
use super::DictTypeUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct DictTypeController;

impl DictTypeController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<DictType, DictTypeCreateDto, DictTypeUpdateDto>(
            "/api/dict-type",
            "dictType",
            router,
        )
    }
}
