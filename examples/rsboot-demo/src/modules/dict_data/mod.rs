//! `DictData` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::DictData;

mod create_dto;
pub use create_dto::DictDataCreateDto;

mod update_dto;
pub use update_dto::DictDataUpdateDto;

mod vo;
pub use vo::DictDataVo;

mod service;
pub use service::DictDataService;

mod controller;
pub use controller::DictDataController;
