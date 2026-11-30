//! `Config` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "Config.rs"]
mod entity;
pub use entity::Config;

#[path = "ConfigCreateDto.rs"]
mod create_dto;
pub use create_dto::ConfigCreateDto;

#[path = "ConfigUpdateDto.rs"]
mod update_dto;
pub use update_dto::ConfigUpdateDto;

#[path = "ConfigVo.rs"]
mod vo;
pub use vo::ConfigVo;

#[path = "ConfigService.rs"]
mod service;
pub use service::ConfigService;

#[path = "ConfigController.rs"]
mod controller;
pub use controller::ConfigController;
