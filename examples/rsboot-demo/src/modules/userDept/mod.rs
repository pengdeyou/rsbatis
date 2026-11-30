//! `UserDept` 模块。

#[path = "UserDept.rs"]
mod entity;
pub use entity::UserDept;

#[path = "UserDeptCreateDto.rs"]
mod create_dto;
pub use create_dto::UserDeptCreateDto;

#[path = "UserDeptUpdateDto.rs"]
mod update_dto;
pub use update_dto::UserDeptUpdateDto;

#[path = "UserDeptVo.rs"]
mod vo;
pub use vo::UserDeptVo;

#[path = "UserDeptService.rs"]
mod service;
pub use service::UserDeptService;

#[path = "UserDeptController.rs"]
mod controller;
pub use controller::UserDeptController;
