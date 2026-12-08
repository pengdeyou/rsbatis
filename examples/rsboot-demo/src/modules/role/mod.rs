//! `Role` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::Role;

mod create_dto;
pub use create_dto::RoleCreateDto;

mod update_dto;
pub use update_dto::RoleUpdateDto;

mod vo;
pub use vo::RoleVo;

mod service;
pub use service::RoleService;

mod controller;
pub use controller::RoleController;
