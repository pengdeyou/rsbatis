//! 通用 CRUD 路由工厂：一行代码给一个模块装上 9 个端点。
//!
//! 对应 Python 版 `controller/crud_factory.py` 的 `crud_router(...)`：
//!
//! | 方法 | 路径 | 说明 |
//! |------|------|------|
//! | GET | `{prefix}` | 全量列表（任意列过滤 + keyword + sortBy/sort） |
//! | GET | `{prefix}/page` | 分页列表 |
//! | POST | `{prefix}` | 新增 |
//! | POST | `{prefix}/batch` | 批量新增（逐条独立） |
//! | GET | `{prefix}/{pk}` | 详情 |
//! | PUT | `{prefix}/{pk}` | 更新（只写传了的字段） |
//! | PUT | `{prefix}/{pk}/status` | 启停（实体有 status/enable 列才注册） |
//! | DELETE | `{prefix}/batch` | 批量删除 |
//! | DELETE | `{prefix}/{pk}` | 删除（软删优先） |
//!
//! 路由顺序按 Python 版保持：静态段（`/page`、`/batch`）先于 `/{pk}` 注册。
//! rsboot 的路由树本身优先匹配字面量，但这个顺序仍然保留，避免换成任何
//! 前缀树实现时"`/page` 被 `/{pk}` 抢走"。

use crate::common::CrudService;
use crate::common::PageOut;
use crate::common::{ids_from_request, BatchItems, ListQuery, StatusValue};
use crate::controller::api::{self, ApiResult, ApiRouter};
use rsboot::{Context, Request, Router};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

/// 装配一个模块的标准 CRUD 路由。
pub fn router<E, C, U>(prefix: &str, tag: &str, router: Router) -> rsboot::Result<Router>
where
    E: CrudService,
    C: DeserializeOwned + Serialize + 'static,
    U: DeserializeOwned + Serialize + 'static,
{
    // tag 只用于文档分组说明；rsboot 的 OpenAPI 按路径前缀推导 tags
    let _ = tag;

    let one = format!("{prefix}/{{pk}}");
    let mut router = router;

    router = router.get_api(prefix, list_all::<E>)?;
    router = router.get_api(&format!("{prefix}/page"), page_all::<E>)?;
    router = router.post_api(&format!("{prefix}/batch"), batch_create::<E>)?;
    router = router.post_api(prefix, create::<E, C>)?;
    router = router.get_api(&one, detail::<E>)?;
    if E::STATUS_COL.is_some() {
        router = router.put_api(&format!("{one}/status"), set_status::<E>)?;
    }
    router = router.put_api(&one, update::<E, U>)?;
    router = router.delete_api(&format!("{prefix}/batch"), batch_delete::<E>)?;
    router = router.delete_api(&one, delete::<E>)?;

    Ok(router)
}

fn query(req: &Request) -> ApiResult<ListQuery> {
    ListQuery::from_request(req).map_err(|e| api::fail(&e))
}

fn list_all<E: CrudService>(req: &mut Request, ctx: &Context) -> ApiResult {
    let q = query(req)?;
    let rows = api::db(ctx, |db| E::list(db, &q))?;
    api::ok(rows.iter().map(|row| row.vo()).collect::<Vec<_>>())
}

fn page_all<E: CrudService>(req: &mut Request, ctx: &Context) -> ApiResult {
    let q = query(req)?;
    let page = api::db(ctx, |db| E::page(db, &q))?;
    let list: Vec<E::Vo> = page.items.iter().map(|row| row.vo()).collect();
    api::ok(PageOut::new(page.total, page.page_no, page.page_size, list))
}

fn create<E: CrudService, C: DeserializeOwned + Serialize>(
    req: &mut Request,
    ctx: &Context,
) -> ApiResult {
    let dto: C = api::json(req)?;
    let entity = api::db(ctx, |db| E::create::<C>(db, &dto))?;
    api::ok_msg("创建成功", entity.vo())
}

fn update<E: CrudService, U: DeserializeOwned + Serialize>(
    req: &mut Request,
    ctx: &Context,
) -> ApiResult {
    let id: i64 = api::path(req)?;
    let dto: U = api::json(req)?;
    let entity = api::db(ctx, |db| E::update::<U>(db, id, &dto))?;
    api::ok_msg("更新成功", entity.vo())
}

fn detail<E: CrudService>(req: &mut Request, ctx: &Context) -> ApiResult {
    let id: i64 = api::path(req)?;
    let entity = api::db(ctx, |db| E::get(db, id))?;
    api::ok(entity.vo())
}

fn set_status<E: CrudService>(req: &mut Request, ctx: &Context) -> ApiResult {
    let id: i64 = api::path(req)?;
    let body: StatusValue = api::json(req)?;
    let value = body
        .pick()
        .ok_or_else(|| api::validation("缺少 status 取值"))?;

    let entity = api::db(ctx, |db| E::set_status(db, id, value))?;
    api::ok_msg("状态已更新", entity.vo())
}

fn delete<E: CrudService>(req: &mut Request, ctx: &Context) -> ApiResult {
    let id: i64 = api::path(req)?;
    api::db(ctx, |db| E::remove(db, id))?;
    api::ok_msg("删除成功", Value::Null)
}

fn batch_create<E: CrudService>(req: &mut Request, ctx: &Context) -> ApiResult {
    let body: BatchItems = api::json(req)?;
    if body.items.is_empty() {
        return Err(api::validation("items 必须是非空数组"));
    }

    let (created, failed) = api::db(ctx, |db| Ok(E::batch_create(db, body.items)))?;
    let success = created.len();
    let items: Vec<E::Vo> = created.iter().map(|row| row.vo()).collect();
    let code = if success > 0 { 200 } else { 422 };
    api::with_code(
        code,
        format!("批量新增：成功 {success} 条"),
        json!({"success": success, "failed": failed, "items": items}),
    )
}

fn batch_delete<E: CrudService>(req: &mut Request, ctx: &Context) -> ApiResult {
    let ids = ids_from_request(req).map_err(|e| api::fail(&e))?;
    let result = api::db(ctx, |db| E::batch_remove(db, ids))?;
    let success = result.success;
    api::ok_msg(format!("批量删除：成功 {success} 条"), result)
}
