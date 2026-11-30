//! `DictData` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "DictData.rs"]
mod entity;
pub use entity::DictData;

#[path = "DictDataCreateDto.rs"]
mod create_dto;
pub use create_dto::DictDataCreateDto;

#[path = "DictDataUpdateDto.rs"]
mod update_dto;
pub use update_dto::DictDataUpdateDto;

#[path = "DictDataVo.rs"]
mod vo;
pub use vo::DictDataVo;

#[path = "DictDataService.rs"]
mod service;
pub use service::DictDataService;

#[path = "DictDataController.rs"]
mod controller;
pub use controller::DictDataController;
