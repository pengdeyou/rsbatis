//! `UserRole` 模块。

mod entity;
pub use entity::UserRole;

mod create_dto;
pub use create_dto::UserRoleCreateDto;

mod update_dto;
pub use update_dto::UserRoleUpdateDto;

mod vo;
pub use vo::UserRoleVo;

mod service;
pub use service::UserRoleService;

mod controller;
pub use controller::UserRoleController;
