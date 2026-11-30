//! `OperationLog` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "OperationLog.rs"]
mod entity;
pub use entity::OperationLog;

#[path = "OperationLogCreateDto.rs"]
mod create_dto;
pub use create_dto::OperationLogCreateDto;

#[path = "OperationLogUpdateDto.rs"]
mod update_dto;
pub use update_dto::OperationLogUpdateDto;

#[path = "OperationLogVo.rs"]
mod vo;
pub use vo::OperationLogVo;

#[path = "OperationLogService.rs"]
mod service;
pub use service::OperationLogService;

#[path = "OperationLogController.rs"]
mod controller;
pub use controller::OperationLogController;
