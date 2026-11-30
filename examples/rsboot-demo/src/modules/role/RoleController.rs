//! `Role` 控制器：标准 CRUD + 角色树 + 菜单授权 + 权限策略。

use super::Role;
use super::RoleCreateDto;
use super::RoleService;
use super::RoleUpdateDto;
use crate::common::BindIds;
use crate::controller::api::{self, ApiResult, ApiRouter};
use rsboot::{Context, Request, Router};
use serde_json::json;

pub struct RoleController;

impl RoleController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        let mut router = router;
        router = router.get_api("/api/role/tree", tree)?;
        router = router.get_api("/api/role/{rid}/menus", menus)?;
        router = router.put_api("/api/role/{rid}/menus", bind_menus)?;
        router = router.get_api("/api/role/{rid}/permissions", permissions)?;

        crate::controller::crud::router::<Role, RoleCreateDto, RoleUpdateDto>(
            "/api/role",
            "role",
            router,
        )
    }
}

fn tree(_req: &mut Request, ctx: &Context) -> ApiResult {
    let data = api::db(ctx, |db| RoleService::new(db).tree())?;
    api::ok(data)
}

fn menus(req: &mut Request, ctx: &Context) -> ApiResult {
    let rid = api::path(req)?;
    let (ids, menus) = api::db(ctx, |db| {
        let mut svc = RoleService::new(db);
        Ok((svc.menu_ids(rid)?, svc.menus(rid)?))
    })?;
    api::ok(json!({"role_id": rid, "menu_ids": ids, "menus": menus}))
}

fn bind_menus(req: &mut Request, ctx: &Context) -> ApiResult {
    let rid = api::path(req)?;
    let BindIds { ids } = api::json(req)?;
    api::db(ctx, |db| RoleService::new(db).bind_menus(rid, ids.clone()))?;
    api::ok_msg("菜单授权已更新", json!({"role_id": rid, "menu_ids": ids}))
}

fn permissions(req: &mut Request, ctx: &Context) -> ApiResult {
    let rid = api::path(req)?;
    let rows = api::db(ctx, |db| RoleService::new(db).permissions(rid))?;
    api::ok(json!({"role_id": rid, "permissions": rows}))
}
