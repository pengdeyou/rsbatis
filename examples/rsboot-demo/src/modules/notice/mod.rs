//! `Notice` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::Notice;

mod create_dto;
pub use create_dto::NoticeCreateDto;

mod update_dto;
pub use update_dto::NoticeUpdateDto;

mod vo;
pub use vo::NoticeVo;

mod service;
pub use service::NoticeService;

mod controller;
pub use controller::NoticeController;
