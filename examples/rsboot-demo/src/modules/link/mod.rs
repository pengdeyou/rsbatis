//! `Link` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::Link;

mod create_dto;
pub use create_dto::LinkCreateDto;

mod update_dto;
pub use update_dto::LinkUpdateDto;

mod vo;
pub use vo::LinkVo;

mod service;
pub use service::LinkService;

mod controller;
pub use controller::LinkController;
