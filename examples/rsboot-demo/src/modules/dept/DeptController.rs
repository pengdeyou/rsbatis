//! `Dept` 控制器：标准 CRUD + 部门树 + 子部门 + 移动。
//!
//! 移动接口的 `parent_id` 既支持查询串也支持 JSON body（与 Flask/FastAPI 版同一套调用方式）。

use super::Dept;
use super::DeptCreateDto;
use super::DeptService;
use super::DeptUpdateDto;
use crate::common::Model;
use crate::controller::api::{self, ApiResult, ApiRouter};
use rsboot::{Context, Request, Router};
use serde_json::json;

pub struct DeptController;

impl DeptController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        let mut router = router;
        router = router.get_api("/api/dept/tree", tree)?;
        router = router.get_api("/api/dept/{did}/children", children)?;
        router = router.put_api("/api/dept/{did}/move", move_dept)?;

        crate::controller::crud::router::<Dept, DeptCreateDto, DeptUpdateDto>(
            "/api/dept",
            "dept",
            router,
        )
    }
}

fn tree(_req: &mut Request, ctx: &Context) -> ApiResult {
    let data = api::db(ctx, |db| DeptService::new(db).tree())?;
    api::ok(data)
}

fn children(req: &mut Request, ctx: &Context) -> ApiResult {
    let did = api::path(req)?;
    let rows = api::db(ctx, |db| DeptService::new(db).children(did))?;
    api::ok(json!(rows.iter().map(|d| d.vo()).collect::<Vec<_>>()))
}

fn move_dept(req: &mut Request, ctx: &Context) -> ApiResult {
    let did = api::path(req)?;
    let parent_id = api::parent_id(req)?;
    let dept = api::db(ctx, |db| DeptService::new(db).move_to(did, parent_id))?;
    api::ok_msg("部门已移动", dept.vo())
}
