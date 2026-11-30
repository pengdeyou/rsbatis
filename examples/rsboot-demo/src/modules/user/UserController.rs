//! `User` 控制器：9 个标准端点 + 登录 / 重置密码 / 绑定关系 / 菜单与权限聚合。
//!
//! 路由顺序与 Python 版一致：静态段与多段路由先注册，通用 CRUD（含 `/{pk}`）最后。

use super::service::{brief, UserService};
use super::User;
use super::UserCreateDto;
use super::UserUpdateDto;
use crate::common::BindIds;
use crate::common::BizError;
use crate::controller::api::{self, ApiResult, ApiRouter};
use rsboot::{Context, Request, Router};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Debug, Deserialize)]
struct LoginDto {
    username: String,
    password: String,
}

pub struct UserController;

impl UserController {
    pub fn register(router: Router) -> rsboot::Result<Router> {
        let uid_password = "/api/user/{uid}/password";
        let uid_roles = "/api/user/{uid}/roles";
        let uid_depts = "/api/user/{uid}/depts";
        let uid_groups = "/api/user/{uid}/groups";
        let uid_group = "/api/user/{uid}/groups/{gid}";
        let uid_menus = "/api/user/{uid}/menus";
        let uid_permissions = "/api/user/{uid}/permissions";

        let mut router = router;
        router = router.post_api("/api/user/login", login)?;
        router = router.put_api(uid_password, reset_password)?;
        router = router.get_api(uid_roles, list_roles)?;
        router = router.put_api(uid_roles, bind_roles)?;
        router = router.get_api(uid_depts, list_depts)?;
        router = router.put_api(uid_depts, bind_depts)?;
        router = router.get_api(uid_groups, list_groups)?;
        router = router.put_api(uid_groups, bind_groups)?;
        router = router.post_api(uid_group, add_group)?;
        router = router.delete_api(uid_group, remove_group)?;
        router = router.get_api(uid_menus, list_menus)?;
        router = router.get_api(uid_permissions, list_permissions)?;

        crate::controller::crud::router::<User, UserCreateDto, UserUpdateDto>(
            "/api/user",
            "user",
            router,
        )
    }
}

fn login(req: &mut Request, ctx: &Context) -> ApiResult {
    let dto: LoginDto = api::json(req)?;
    let data = api::db(ctx, |db| {
        let mut svc = UserService::new(db);
        let user = svc.authenticate(&dto.username, &dto.password)?;
        Ok(json!({
            "user": brief(&user),
            "roles": svc.role_vos(user.id)?,
            "permissions": svc.permissions(user.id)?,
        }))
    })?;
    api::ok_msg("登录成功", data)
}

fn password_of(body: &[u8]) -> Result<String, BizError> {
    let value: Value = serde_json::from_slice(body)
        .map_err(|e| BizError::validation(format!("请求体解析失败：{e}")))?;
    match value.get("password").and_then(|v| v.as_str()) {
        Some(p) if p.len() >= 6 => Ok(p.to_string()),
        _ => Err(BizError::validation("password 必填且不少于 6 位")),
    }
}

fn reset_password(req: &mut Request, ctx: &Context) -> ApiResult {
    let uid = api::path(req)?;
    let body = req.take_body();
    let password = password_of(&body).map_err(|e| api::fail(&e))?;
    let user = api::db(ctx, |db| {
        UserService::new(db).reset_password(uid, &password)
    })?;
    api::ok_msg("密码已重置", brief(&user))
}

fn list_roles(req: &mut Request, ctx: &Context) -> ApiResult {
    let uid = api::path(req)?;
    let roles = api::db(ctx, |db| UserService::new(db).role_vos(uid))?;
    api::ok(json!({"user_id": uid, "roles": roles}))
}

fn bind_roles(req: &mut Request, ctx: &Context) -> ApiResult {
    let uid = api::path(req)?;
    let BindIds { ids } = api::json(req)?;
    let roles = api::db(ctx, |db| {
        let mut svc = UserService::new(db);
        svc.bind_roles(uid, ids)?;
        svc.role_vos(uid)
    })?;
    api::ok_msg("角色绑定已更新", json!({"user_id": uid, "roles": roles}))
}

fn list_depts(req: &mut Request, ctx: &Context) -> ApiResult {
    let uid = api::path(req)?;
    let depts = api::db(ctx, |db| UserService::new(db).dept_vos(uid))?;
    api::ok(json!({"user_id": uid, "depts": depts}))
}

fn bind_depts(req: &mut Request, ctx: &Context) -> ApiResult {
    let uid = api::path(req)?;
    let BindIds { ids } = api::json(req)?;
    let depts = api::db(ctx, |db| {
        let mut svc = UserService::new(db);
        svc.bind_depts(uid, ids)?;
        svc.dept_vos(uid)
    })?;
    api::ok_msg("部门归属已更新", json!({"user_id": uid, "depts": depts}))
}

fn list_groups(req: &mut Request, ctx: &Context) -> ApiResult {
    let uid = api::path(req)?;
    let (ids, groups) = api::db(ctx, |db| {
        let mut svc = UserService::new(db);
        Ok((svc.group_ids(uid)?, svc.group_vos(uid)?))
    })?;
    api::ok(json!({"user_id": uid, "group_ids": ids, "groups": groups}))
}

fn bind_groups(req: &mut Request, ctx: &Context) -> ApiResult {
    let uid = api::path(req)?;
    let BindIds { ids } = api::json(req)?;
    let (group_ids, groups) = api::db(ctx, |db| {
        let mut svc = UserService::new(db);
        svc.bind_groups(uid, ids)?;
        Ok((svc.group_ids(uid)?, svc.group_vos(uid)?))
    })?;
    api::ok_msg(
        "用户组归属已更新",
        json!({"user_id": uid, "group_ids": group_ids, "groups": groups}),
    )
}

fn add_group(req: &mut Request, ctx: &Context) -> ApiResult {
    let (uid, gid): (i64, i64) = api::path(req)?;
    let changed = api::db(ctx, |db| UserService::new(db).add_group(uid, gid))?;
    let msg = if changed {
        "已加入用户组"
    } else {
        "已在该用户组内"
    };
    api::ok_msg(
        msg,
        json!({"user_id": uid, "group_id": gid, "changed": changed}),
    )
}

fn remove_group(req: &mut Request, ctx: &Context) -> ApiResult {
    let (uid, gid): (i64, i64) = api::path(req)?;
    api::db(ctx, |db| UserService::new(db).remove_group(uid, gid))?;
    api::ok_msg("已移出用户组", json!({"user_id": uid, "group_id": gid}))
}

fn list_menus(req: &mut Request, ctx: &Context) -> ApiResult {
    let uid = api::path(req)?;
    let menus = api::db(ctx, |db| UserService::new(db).menus(uid))?;
    api::ok(json!({"user_id": uid, "menus": menus}))
}

fn list_permissions(req: &mut Request, ctx: &Context) -> ApiResult {
    let uid = api::path(req)?;
    let (role_ids, permissions) = api::db(ctx, |db| {
        let mut svc = UserService::new(db);
        Ok((svc.role_ids(uid)?, svc.permissions(uid)?))
    })?;
    api::ok(json!({
        "user_id": uid,
        "role_ids": role_ids,
        "permissions": permissions,
    }))
}
