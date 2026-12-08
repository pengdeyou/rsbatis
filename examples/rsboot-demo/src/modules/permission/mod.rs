//! `Permission` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::Permission;

mod create_dto;
pub use create_dto::PermissionCreateDto;

mod update_dto;
pub use update_dto::PermissionUpdateDto;

mod vo;
pub use vo::PermissionVo;

mod service;
pub use service::PermissionService;

mod controller;
pub use controller::PermissionController;
