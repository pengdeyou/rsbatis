//! `Post` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

mod entity;
pub use entity::Post;

mod create_dto;
pub use create_dto::PostCreateDto;

mod update_dto;
pub use update_dto::PostUpdateDto;

mod vo;
pub use vo::PostVo;

mod service;
pub use service::PostService;

mod controller;
pub use controller::PostController;
