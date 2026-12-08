//! `Tenant` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::Tenant;

mod create_dto;
pub use create_dto::TenantCreateDto;

mod update_dto;
pub use update_dto::TenantUpdateDto;

mod vo;
pub use vo::TenantVo;

mod service;
pub use service::TenantService;

mod controller;
pub use controller::TenantController;
