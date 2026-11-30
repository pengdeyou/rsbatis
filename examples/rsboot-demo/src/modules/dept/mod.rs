//! `Dept` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "Dept.rs"]
mod entity;
pub use entity::Dept;

#[path = "DeptCreateDto.rs"]
mod create_dto;
pub use create_dto::DeptCreateDto;

#[path = "DeptUpdateDto.rs"]
mod update_dto;
pub use update_dto::DeptUpdateDto;

#[path = "DeptVo.rs"]
mod vo;
pub use vo::DeptVo;

#[path = "DeptService.rs"]
mod service;
pub use service::DeptService;

#[path = "DeptController.rs"]
mod controller;
pub use controller::DeptController;
