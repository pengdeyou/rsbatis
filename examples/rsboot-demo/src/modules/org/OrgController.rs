//! `Org` 控制器：9 个标准端点由 `controller::crud` 统一装配。

use super::Org;
use super::OrgCreateDto;
use super::OrgUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct OrgController;

impl OrgController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<Org, OrgCreateDto, OrgUpdateDto>("/api/org", "org", router)
    }
}
