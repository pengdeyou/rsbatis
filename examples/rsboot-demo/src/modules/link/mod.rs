//! `Link` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "Link.rs"]
mod entity;
pub use entity::Link;

#[path = "LinkCreateDto.rs"]
mod create_dto;
pub use create_dto::LinkCreateDto;

#[path = "LinkUpdateDto.rs"]
mod update_dto;
pub use update_dto::LinkUpdateDto;

#[path = "LinkVo.rs"]
mod vo;
pub use vo::LinkVo;

#[path = "LinkService.rs"]
mod service;
pub use service::LinkService;

#[path = "LinkController.rs"]
mod controller;
pub use controller::LinkController;
