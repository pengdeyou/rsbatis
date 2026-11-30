//! `Permission` 控制器：标准 CRUD + 按角色查询策略。

use super::Permission;
use super::PermissionCreateDto;
use super::PermissionService;
use super::PermissionUpdateDto;
use crate::common::Model;
use crate::controller::api::{self, ApiResult, ApiRouter};
use rsboot::{Context, Request, Router};
use serde_json::json;

pub struct PermissionController;

impl PermissionController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        let mut router = router;
        router = router.get_api("/api/permission/by-role/{rid}", by_role)?;

        crate::controller::crud::router::<Permission, PermissionCreateDto, PermissionUpdateDto>(
            "/api/permission",
            "permission",
            router,
        )
    }
}

fn by_role(req: &mut Request, ctx: &Context) -> ApiResult {
    let rid = api::path(req)?;
    let rows = api::db(ctx, |db| PermissionService::new(db).by_role(rid))?;
    api::ok(json!(rows.iter().map(|p| p.vo()).collect::<Vec<_>>()))
}
