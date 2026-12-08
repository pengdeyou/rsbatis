//! `MenuParam` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::MenuParam;

mod create_dto;
pub use create_dto::MenuParamCreateDto;

mod update_dto;
pub use update_dto::MenuParamUpdateDto;

mod vo;
pub use vo::MenuParamVo;

mod service;
pub use service::MenuParamService;

mod controller;
pub use controller::MenuParamController;
