//! `Config` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::Config;

mod create_dto;
pub use create_dto::ConfigCreateDto;

mod update_dto;
pub use update_dto::ConfigUpdateDto;

mod vo;
pub use vo::ConfigVo;

mod service;
pub use service::ConfigService;

mod controller;
pub use controller::ConfigController;
