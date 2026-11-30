//! `Post` 控制器：9 个标准端点由 `controller::crud` 统一装配。

use super::Post;
use super::PostCreateDto;
use super::PostUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct PostController;

impl PostController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<Post, PostCreateDto, PostUpdateDto>("/api/post", "post", router)
    }
}
