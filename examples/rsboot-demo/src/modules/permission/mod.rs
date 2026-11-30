//! `Permission` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "Permission.rs"]
mod entity;
pub use entity::Permission;

#[path = "PermissionCreateDto.rs"]
mod create_dto;
pub use create_dto::PermissionCreateDto;

#[path = "PermissionUpdateDto.rs"]
mod update_dto;
pub use update_dto::PermissionUpdateDto;

#[path = "PermissionVo.rs"]
mod vo;
pub use vo::PermissionVo;

#[path = "PermissionService.rs"]
mod service;
pub use service::PermissionService;

#[path = "PermissionController.rs"]
mod controller;
pub use controller::PermissionController;
