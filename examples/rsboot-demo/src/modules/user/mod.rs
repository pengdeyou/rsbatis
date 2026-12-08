//! `User` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::User;

mod create_dto;
pub use create_dto::UserCreateDto;

mod update_dto;
pub use update_dto::UserUpdateDto;

mod vo;
pub use vo::UserVo;

mod service;
pub use service::UserService;

mod controller;
pub use controller::UserController;
