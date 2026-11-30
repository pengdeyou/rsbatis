//! `UserRole` 模块。

#[path = "UserRole.rs"]
mod entity;
pub use entity::UserRole;

#[path = "UserRoleCreateDto.rs"]
mod create_dto;
pub use create_dto::UserRoleCreateDto;

#[path = "UserRoleUpdateDto.rs"]
mod update_dto;
pub use update_dto::UserRoleUpdateDto;

#[path = "UserRoleVo.rs"]
mod vo;
pub use vo::UserRoleVo;

#[path = "UserRoleService.rs"]
mod service;
pub use service::UserRoleService;

#[path = "UserRoleController.rs"]
mod controller;
pub use controller::UserRoleController;
