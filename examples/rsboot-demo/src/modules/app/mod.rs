//! `App` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::App;

mod create_dto;
pub use create_dto::AppCreateDto;

mod update_dto;
pub use update_dto::AppUpdateDto;

mod vo;
pub use vo::AppVo;

mod service;
pub use service::AppService;

mod controller;
pub use controller::AppController;
