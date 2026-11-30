//! `Tenant` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "Tenant.rs"]
mod entity;
pub use entity::Tenant;

#[path = "TenantCreateDto.rs"]
mod create_dto;
pub use create_dto::TenantCreateDto;

#[path = "TenantUpdateDto.rs"]
mod update_dto;
pub use update_dto::TenantUpdateDto;

#[path = "TenantVo.rs"]
mod vo;
pub use vo::TenantVo;

#[path = "TenantService.rs"]
mod service;
pub use service::TenantService;

#[path = "TenantController.rs"]
mod controller;
pub use controller::TenantController;
