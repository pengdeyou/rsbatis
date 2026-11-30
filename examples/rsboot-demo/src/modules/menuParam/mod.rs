//! `MenuParam` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "MenuParam.rs"]
mod entity;
pub use entity::MenuParam;

#[path = "MenuParamCreateDto.rs"]
mod create_dto;
pub use create_dto::MenuParamCreateDto;

#[path = "MenuParamUpdateDto.rs"]
mod update_dto;
pub use update_dto::MenuParamUpdateDto;

#[path = "MenuParamVo.rs"]
mod vo;
pub use vo::MenuParamVo;

#[path = "MenuParamService.rs"]
mod service;
pub use service::MenuParamService;

#[path = "MenuParamController.rs"]
mod controller;
pub use controller::MenuParamController;
