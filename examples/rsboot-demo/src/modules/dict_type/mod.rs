//! `DictType` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::DictType;

mod create_dto;
pub use create_dto::DictTypeCreateDto;

mod update_dto;
pub use update_dto::DictTypeUpdateDto;

mod vo;
pub use vo::DictTypeVo;

mod service;
pub use service::DictTypeService;

mod controller;
pub use controller::DictTypeController;
