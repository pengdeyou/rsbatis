//! `UserGroup` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::UserGroup;

mod create_dto;
pub use create_dto::UserGroupCreateDto;

mod update_dto;
pub use update_dto::UserGroupUpdateDto;

mod vo;
pub use vo::UserGroupVo;

mod service;
pub use service::UserGroupService;

mod controller;
pub use controller::UserGroupController;
