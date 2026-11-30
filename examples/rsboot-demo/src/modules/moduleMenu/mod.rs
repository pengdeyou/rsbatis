//! `ModuleMenu` 模块。

#[path = "ModuleMenu.rs"]
mod entity;
pub use entity::ModuleMenu;

#[path = "ModuleMenuCreateDto.rs"]
mod create_dto;
pub use create_dto::ModuleMenuCreateDto;

#[path = "ModuleMenuUpdateDto.rs"]
mod update_dto;
pub use update_dto::ModuleMenuUpdateDto;

#[path = "ModuleMenuVo.rs"]
mod vo;
pub use vo::ModuleMenuVo;

#[path = "ModuleMenuService.rs"]
mod service;
pub use service::ModuleMenuService;

#[path = "ModuleMenuController.rs"]
mod controller;
pub use controller::ModuleMenuController;
