//! `Menu` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::Menu;

mod create_dto;
pub use create_dto::MenuCreateDto;

mod update_dto;
pub use update_dto::MenuUpdateDto;

mod vo;
pub use vo::MenuVo;

mod service;
pub use service::MenuService;

mod controller;
pub use controller::MenuController;
