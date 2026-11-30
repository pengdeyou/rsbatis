//! `DictData` 控制器：9 个标准端点由 `controller::crud` 统一装配。

use super::DictData;
use super::DictDataCreateDto;
use super::DictDataUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct DictDataController;

impl DictDataController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<DictData, DictDataCreateDto, DictDataUpdateDto>(
            "/api/dict-data",
            "dictData",
            router,
        )
    }
}
