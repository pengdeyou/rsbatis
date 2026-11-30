//! `Menu` 控制器：标准 CRUD + 菜单树 + 子菜单。

use super::Menu;
use super::MenuCreateDto;
use super::MenuService;
use super::MenuUpdateDto;
use crate::common::Model;
use crate::controller::api::{self, ApiResult, ApiRouter};
use rsboot::{Context, Request, Router};
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize)]
struct MenuTreeQuery {
    module_id: Option<i64>,
}

pub struct MenuController;

impl MenuController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        let mut router = router;
        router = router.get_api("/api/menu/tree", tree)?;
        router = router.get_api("/api/menu/{mid}/children", children)?;

        crate::controller::crud::router::<Menu, MenuCreateDto, MenuUpdateDto>(
            "/api/menu",
            "menu",
            router,
        )
    }
}

fn tree(req: &mut Request, ctx: &Context) -> ApiResult {
    let MenuTreeQuery { module_id } = api::query(req)?;
    let data = api::db(ctx, |db| MenuService::new(db).tree(module_id))?;
    api::ok(data)
}

fn children(req: &mut Request, ctx: &Context) -> ApiResult {
    let mid = api::path(req)?;
    let rows = api::db(ctx, |db| MenuService::new(db).children(mid))?;
    api::ok(json!(rows.iter().map(|m| m.vo()).collect::<Vec<_>>()))
}
