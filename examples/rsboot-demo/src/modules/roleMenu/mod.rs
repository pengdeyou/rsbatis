//! `RoleMenu` 模块。

#[path = "RoleMenu.rs"]
mod entity;
pub use entity::RoleMenu;

#[path = "RoleMenuCreateDto.rs"]
mod create_dto;
pub use create_dto::RoleMenuCreateDto;

#[path = "RoleMenuUpdateDto.rs"]
mod update_dto;
pub use update_dto::RoleMenuUpdateDto;

#[path = "RoleMenuVo.rs"]
mod vo;
pub use vo::RoleMenuVo;

#[path = "RoleMenuService.rs"]
mod service;
pub use service::RoleMenuService;

#[path = "RoleMenuController.rs"]
mod controller;
pub use controller::RoleMenuController;
