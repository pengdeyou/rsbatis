//! `Org` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "Org.rs"]
mod entity;
pub use entity::Org;

#[path = "OrgCreateDto.rs"]
mod create_dto;
pub use create_dto::OrgCreateDto;

#[path = "OrgUpdateDto.rs"]
mod update_dto;
pub use update_dto::OrgUpdateDto;

#[path = "OrgVo.rs"]
mod vo;
pub use vo::OrgVo;

#[path = "OrgService.rs"]
mod service;
pub use service::OrgService;

#[path = "OrgController.rs"]
mod controller;
pub use controller::OrgController;
