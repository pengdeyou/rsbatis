//! `Post` 模块：一个类一个文件（实体 / 入参 / 出参 / 服务 / 控制器）。

#[path = "Post.rs"]
mod entity;
pub use entity::Post;

#[path = "PostCreateDto.rs"]
mod create_dto;
pub use create_dto::PostCreateDto;

#[path = "PostUpdateDto.rs"]
mod update_dto;
pub use update_dto::PostUpdateDto;

#[path = "PostVo.rs"]
mod vo;
pub use vo::PostVo;

#[path = "PostService.rs"]
mod service;
pub use service::PostService;

#[path = "PostController.rs"]
mod controller;
pub use controller::PostController;
