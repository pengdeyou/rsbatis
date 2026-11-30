//! `User` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "User.rs"]
mod entity;
pub use entity::User;

#[path = "UserCreateDto.rs"]
mod create_dto;
pub use create_dto::UserCreateDto;

#[path = "UserUpdateDto.rs"]
mod update_dto;
pub use update_dto::UserUpdateDto;

#[path = "UserVo.rs"]
mod vo;
pub use vo::UserVo;

#[path = "UserService.rs"]
mod service;
pub use service::UserService;

#[path = "UserController.rs"]
mod controller;
pub use controller::UserController;
