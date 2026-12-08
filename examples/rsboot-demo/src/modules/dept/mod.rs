//! `Dept` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::Dept;

mod create_dto;
pub use create_dto::DeptCreateDto;

mod update_dto;
pub use update_dto::DeptUpdateDto;

mod vo;
pub use vo::DeptVo;

mod service;
pub use service::DeptService;

mod controller;
pub use controller::DeptController;
