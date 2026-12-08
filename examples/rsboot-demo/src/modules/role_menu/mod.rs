//! `RoleMenu` 模块。

mod entity;
pub use entity::RoleMenu;

mod create_dto;
pub use create_dto::RoleMenuCreateDto;

mod update_dto;
pub use update_dto::RoleMenuUpdateDto;

mod vo;
pub use vo::RoleMenuVo;

mod service;
pub use service::RoleMenuService;

mod controller;
pub use controller::RoleMenuController;
