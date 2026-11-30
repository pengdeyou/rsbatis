//! `UserGroup` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "UserGroup.rs"]
mod entity;
pub use entity::UserGroup;

#[path = "UserGroupCreateDto.rs"]
mod create_dto;
pub use create_dto::UserGroupCreateDto;

#[path = "UserGroupUpdateDto.rs"]
mod update_dto;
pub use update_dto::UserGroupUpdateDto;

#[path = "UserGroupVo.rs"]
mod vo;
pub use vo::UserGroupVo;

#[path = "UserGroupService.rs"]
mod service;
pub use service::UserGroupService;

#[path = "UserGroupController.rs"]
mod controller;
pub use controller::UserGroupController;
