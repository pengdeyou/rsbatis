//! `OperationLog` 控制器：9 个标准端点由 `controller::crud` 统一装配。

use super::OperationLog;
use super::OperationLogCreateDto;
use super::OperationLogUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct OperationLogController;

impl OperationLogController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<OperationLog, OperationLogCreateDto, OperationLogUpdateDto>(
            "/api/log", "log", router,
        )
    }
}
