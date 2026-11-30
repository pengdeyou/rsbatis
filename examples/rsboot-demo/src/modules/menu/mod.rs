//! `Menu` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "Menu.rs"]
mod entity;
pub use entity::Menu;

#[path = "MenuCreateDto.rs"]
mod create_dto;
pub use create_dto::MenuCreateDto;

#[path = "MenuUpdateDto.rs"]
mod update_dto;
pub use update_dto::MenuUpdateDto;

#[path = "MenuVo.rs"]
mod vo;
pub use vo::MenuVo;

#[path = "MenuService.rs"]
mod service;
pub use service::MenuService;

#[path = "MenuController.rs"]
mod controller;
pub use controller::MenuController;
