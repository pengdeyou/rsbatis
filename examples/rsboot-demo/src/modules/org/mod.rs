//! `Org` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::Org;

mod create_dto;
pub use create_dto::OrgCreateDto;

mod update_dto;
pub use update_dto::OrgUpdateDto;

mod vo;
pub use vo::OrgVo;

mod service;
pub use service::OrgService;

mod controller;
pub use controller::OrgController;
