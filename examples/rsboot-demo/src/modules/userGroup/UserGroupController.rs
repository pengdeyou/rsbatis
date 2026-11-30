//! `UserGroup` 控制器：标准 CRUD + 用户组树 + 子用户组 + 成员管理 + 移动。

use super::UserGroup;
use super::UserGroupCreateDto;
use super::UserGroupService;
use super::UserGroupUpdateDto;
use crate::common::BindIds;
use crate::common::Model;
use crate::controller::api::{self, ApiResult, ApiRouter};
use rsboot::{Context, Request, Router};
use serde_json::json;

pub struct UserGroupController;

impl UserGroupController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        let mut router = router;
        router = router.get_api("/api/user-group/tree", tree)?;
        router = router.get_api("/api/user-group/{gid}/children", children)?;
        router = router.get_api("/api/user-group/{gid}/users", members)?;
        router = router.put_api("/api/user-group/{gid}/users", bind_members)?;
        router = router.post_api("/api/user-group/{gid}/users/{uid}", add_member)?;
        router = router.delete_api("/api/user-group/{gid}/users/{uid}", remove_member)?;
        router = router.put_api("/api/user-group/{gid}/move", move_group)?;

        crate::controller::crud::router::<UserGroup, UserGroupCreateDto, UserGroupUpdateDto>(
            "/api/user-group",
            "userGroup",
            router,
        )
    }
}

fn tree(_req: &mut Request, ctx: &Context) -> ApiResult {
    let data = api::db(ctx, |db| UserGroupService::new(db).tree())?;
    api::ok(data)
}

fn children(req: &mut Request, ctx: &Context) -> ApiResult {
    let gid = api::path(req)?;
    let rows = api::db(ctx, |db| UserGroupService::new(db).children(gid))?;
    api::ok(json!(rows.iter().map(|g| g.vo()).collect::<Vec<_>>()))
}

fn members(req: &mut Request, ctx: &Context) -> ApiResult {
    let gid = api::path(req)?;
    let users = api::db(ctx, |db| UserGroupService::new(db).users_of(gid))?;
    api::ok(json!({"group_id": gid, "users": users}))
}

fn bind_members(req: &mut Request, ctx: &Context) -> ApiResult {
    let gid = api::path(req)?;
    let BindIds { ids } = api::json(req)?;
    let users = api::db(ctx, |db| {
        let mut svc = UserGroupService::new(db);
        svc.bind_users(gid, ids)?;
        svc.users_of(gid)
    })?;
    api::ok_msg("成员绑定已更新", json!({"group_id": gid, "users": users}))
}

fn add_member(req: &mut Request, ctx: &Context) -> ApiResult {
    let (gid, uid): (i64, i64) = api::path(req)?;
    let changed = api::db(ctx, |db| UserGroupService::new(db).add_user(gid, uid))?;
    let msg = if changed {
        "成员已加入"
    } else {
        "成员已在该用户组内"
    };
    api::ok_msg(
        msg,
        json!({"group_id": gid, "user_id": uid, "changed": changed}),
    )
}

fn remove_member(req: &mut Request, ctx: &Context) -> ApiResult {
    let (gid, uid): (i64, i64) = api::path(req)?;
    api::db(ctx, |db| UserGroupService::new(db).remove_user(gid, uid))?;
    api::ok_msg("成员已移出", json!({"group_id": gid, "user_id": uid}))
}

fn move_group(req: &mut Request, ctx: &Context) -> ApiResult {
    let gid = api::path(req)?;
    let parent_id = api::parent_id(req)?;
    let group = api::db(ctx, |db| UserGroupService::new(db).move_to(gid, parent_id))?;
    api::ok_msg("用户组已移动", group.vo())
}
