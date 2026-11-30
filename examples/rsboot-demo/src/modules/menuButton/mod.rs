//! `MenuButton` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "MenuButton.rs"]
mod entity;
pub use entity::MenuButton;

#[path = "MenuButtonCreateDto.rs"]
mod create_dto;
pub use create_dto::MenuButtonCreateDto;

#[path = "MenuButtonUpdateDto.rs"]
mod update_dto;
pub use update_dto::MenuButtonUpdateDto;

#[path = "MenuButtonVo.rs"]
mod vo;
pub use vo::MenuButtonVo;

#[path = "MenuButtonService.rs"]
mod service;
pub use service::MenuButtonService;

#[path = "MenuButtonController.rs"]
mod controller;
pub use controller::MenuButtonController;
