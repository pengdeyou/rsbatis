//! 路由注册表：与 Python 版 `controller/__init__.py` 的 `ROUTERS` 顺序一致。
//!
//! Python 端要手工把含 `{id}` 的路由排到后面，是因为 FastAPI 按声明顺序匹配；
//! rsboot 的路由树按段类型（字面量优先于参数）匹配，但这里的注册顺序仍然
//! 保持原样，方便两边对照着读。

use crate::common as resp;
use crate::modules;
use rsboot::{ApiError, Context, Request, Response, Router};
use serde_json::Value;

pub mod api;
pub mod crud;

pub fn register(router: Router) -> rsboot::Result<Router> {
    let mut router = router;

    router = router.get("/health", health)?;

    router = modules::user::UserController::register(router)?;
    router = modules::user_role::UserRoleController::register(router)?;
    router = modules::user_dept::UserDeptController::register(router)?;
    router = modules::user_group::UserGroupController::register(router)?;
    router = modules::role::RoleController::register(router)?;
    router = modules::role_menu::RoleMenuController::register(router)?;
    router = modules::role_button::RoleButtonController::register(router)?;
    router = modules::menu::MenuController::register(router)?;
    router = modules::menu_button::MenuButtonController::register(router)?;
    router = modules::menu_param::MenuParamController::register(router)?;
    router = modules::permission::PermissionController::register(router)?;
    router = modules::dept::DeptController::register(router)?;
    router = modules::org::OrgController::register(router)?;
    router = modules::post::PostController::register(router)?;
    router = modules::tenant::TenantController::register(router)?;
    router = modules::module::ModuleController::register(router)?;
    router = modules::module_menu::ModuleMenuController::register(router)?;
    router = modules::app::AppController::register(router)?;
    router = modules::link::LinkController::register(router)?;
    router = modules::dict_type::DictTypeController::register(router)?;
    router = modules::dict_data::DictDataController::register(router)?;
    router = modules::config::ConfigController::register(router)?;
    router = modules::notice::NoticeController::register(router)?;
    router = modules::log::OperationLogController::register(router)?;

    Ok(router)
}

fn health(_req: &mut Request, _ctx: &Context) -> Result<Response, ApiError> {
    Ok(resp::ok_msg("rsboot ok", Value::Null))
}
