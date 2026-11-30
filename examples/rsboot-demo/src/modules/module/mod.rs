//! `Module` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "Module.rs"]
mod entity;
pub use entity::Module;

#[path = "ModuleCreateDto.rs"]
mod create_dto;
pub use create_dto::ModuleCreateDto;

#[path = "ModuleUpdateDto.rs"]
mod update_dto;
pub use update_dto::ModuleUpdateDto;

#[path = "ModuleVo.rs"]
mod vo;
pub use vo::ModuleVo;

#[path = "ModuleService.rs"]
mod service;
pub use service::ModuleService;

#[path = "ModuleController.rs"]
mod controller;
pub use controller::ModuleController;
