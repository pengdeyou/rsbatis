//! `App` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "App.rs"]
mod entity;
pub use entity::App;

#[path = "AppCreateDto.rs"]
mod create_dto;
pub use create_dto::AppCreateDto;

#[path = "AppUpdateDto.rs"]
mod update_dto;
pub use update_dto::AppUpdateDto;

#[path = "AppVo.rs"]
mod vo;
pub use vo::AppVo;

#[path = "AppService.rs"]
mod service;
pub use service::AppService;

#[path = "AppController.rs"]
mod controller;
pub use controller::AppController;
