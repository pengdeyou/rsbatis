//! `DictType` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "DictType.rs"]
mod entity;
pub use entity::DictType;

#[path = "DictTypeCreateDto.rs"]
mod create_dto;
pub use create_dto::DictTypeCreateDto;

#[path = "DictTypeUpdateDto.rs"]
mod update_dto;
pub use update_dto::DictTypeUpdateDto;

#[path = "DictTypeVo.rs"]
mod vo;
pub use vo::DictTypeVo;

#[path = "DictTypeService.rs"]
mod service;
pub use service::DictTypeService;

#[path = "DictTypeController.rs"]
mod controller;
pub use controller::DictTypeController;
