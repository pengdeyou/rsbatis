//! `UserDept` 模块。

mod entity;
pub use entity::UserDept;

mod create_dto;
pub use create_dto::UserDeptCreateDto;

mod update_dto;
pub use update_dto::UserDeptUpdateDto;

mod vo;
pub use vo::UserDeptVo;

mod service;
pub use service::UserDeptService;

mod controller;
pub use controller::UserDeptController;
