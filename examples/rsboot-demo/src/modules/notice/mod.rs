//! `Notice` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "Notice.rs"]
mod entity;
pub use entity::Notice;

#[path = "NoticeCreateDto.rs"]
mod create_dto;
pub use create_dto::NoticeCreateDto;

#[path = "NoticeUpdateDto.rs"]
mod update_dto;
pub use update_dto::NoticeUpdateDto;

#[path = "NoticeVo.rs"]
mod vo;
pub use vo::NoticeVo;

#[path = "NoticeService.rs"]
mod service;
pub use service::NoticeService;

#[path = "NoticeController.rs"]
mod controller;
pub use controller::NoticeController;
