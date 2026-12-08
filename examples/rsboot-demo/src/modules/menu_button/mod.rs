//! `MenuButton` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::MenuButton;

mod create_dto;
pub use create_dto::MenuButtonCreateDto;

mod update_dto;
pub use update_dto::MenuButtonUpdateDto;

mod vo;
pub use vo::MenuButtonVo;

mod service;
pub use service::MenuButtonService;

mod controller;
pub use controller::MenuButtonController;
