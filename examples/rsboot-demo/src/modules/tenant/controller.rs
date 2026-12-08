//! `Tenant` 控制器：9 个标准端点由 `controller::crud` 统一装配。

use super::Tenant;
use super::TenantCreateDto;
use super::TenantUpdateDto;
use crate::controller::crud;
use rsboot::Router;

pub struct TenantController;

impl TenantController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        crud::router::<Tenant, TenantCreateDto, TenantUpdateDto>("/api/tenant", "tenant", router)
    }
}
