//! `Role` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "Role.rs"]
mod entity;
pub use entity::Role;

#[path = "RoleCreateDto.rs"]
mod create_dto;
pub use create_dto::RoleCreateDto;

#[path = "RoleUpdateDto.rs"]
mod update_dto;
pub use update_dto::RoleUpdateDto;

#[path = "RoleVo.rs"]
mod vo;
pub use vo::RoleVo;

#[path = "RoleService.rs"]
mod service;
pub use service::RoleService;

#[path = "RoleController.rs"]
mod controller;
pub use controller::RoleController;
