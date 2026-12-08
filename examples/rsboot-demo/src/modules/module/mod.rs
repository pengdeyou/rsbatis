//! `Module` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::Module;

mod create_dto;
pub use create_dto::ModuleCreateDto;

mod update_dto;
pub use update_dto::ModuleUpdateDto;

mod vo;
pub use vo::ModuleVo;

mod service;
pub use service::ModuleService;

mod controller;
pub use controller::ModuleController;
