//! 控制器薄封装：把"提取参数 / 进库 / 造响应"三件事各收敛成一个 `?`。
//!
//! 控制器里最常见的噪音是这一段：
//!
//! ```ignore
//! let uid = match Path::<i64>::from_request(req) {
//!     Ok(Path(id)) => id,
//!     Err(e) => return Ok(resp::fail_api(e)),
//! };
//! match resp::with_db(ctx, |db| ...) {
//!     Ok(v) => Ok(resp::ok(v)),
//!     Err(e) => Ok(resp::fail(&e)),
//! }
//! ```
//!
//! 这里定义 `ApiResult<T> = Result<T, Response>`：错误分支已经是"可以直接返回的响应"，
//! 于是 `?` 就够用了。`ApiRouter` 扩展把 `Err` 翻成 `Ok`，对 rsboot 的路由树透明。
//!
//! 与 `resp` 的分工：`resp` 负责"长什么样"，`api` 负责"怎么少写几行"。

use crate::common as resp;
use crate::common::{BizError, BizResult};
use rsbatis::{Engine, Session};
use rsboot::{ApiError, Context, FromRequest, Json, Path, Query, Request, Response, Router};
use serde::de::DeserializeOwned;
use serde::Serialize;

/// 控制器的返回类型：`Err` 里放的是已经构造好的错误响应。
pub type ApiResult<T = Response> = Result<T, Response>;

pub fn fail(e: &BizError) -> Response {
    resp::fail(e)
}

pub fn validation(msg: impl Into<String>) -> Response {
    resp::fail(&BizError::validation(msg))
}

pub fn bad_request(msg: impl Into<String>) -> Response {
    resp::fail(&BizError::bad_request(msg))
}

/// 路径参数：`/{id}` 或 `/{a}/{b}`（多参数按模板顺序反序列化成元组）。
pub fn path<T: DeserializeOwned>(req: &mut Request) -> ApiResult<T> {
    Path::<T>::from_request(req)
        .map(|Path(v)| v)
        .map_err(resp::fail_api)
}

/// 查询串（`Query<T>`，T 用 `serde` 反序列化）。
pub fn query<T: DeserializeOwned>(req: &mut Request) -> ApiResult<T> {
    Query::<T>::from_request(req)
        .map(|Query(v)| v)
        .map_err(resp::fail_api)
}

/// JSON 请求体。
pub fn json<T: DeserializeOwned>(req: &mut Request) -> ApiResult<T> {
    Json::<T>::from_request(req)
        .map(|Json(v)| v)
        .map_err(resp::fail_api)
}

/// 在默认库上跑一段业务代码；`BizError` 直接变成错误响应。
pub fn db<T>(ctx: &Context, f: impl FnOnce(&mut Session<Engine>) -> BizResult<T>) -> ApiResult<T> {
    resp::with_db(ctx, f).map_err(|e| resp::fail(&e))
}

/// 移动类接口的 `parent_id`：查询串优先，其次 JSON body，都没有按 0（挂到根）。
pub fn parent_id(req: &mut Request) -> ApiResult<i64> {
    let pairs: Vec<(String, String)> = serde_urlencoded::from_str(req.query)
        .map_err(|e| validation(format!("查询串解析失败：{e}")))?;
    for (key, value) in pairs {
        if key == "parent_id" {
            return value
                .parse::<i64>()
                .map_err(|_| validation(format!("parent_id 必须是整数，收到 `{value}`")));
        }
    }

    let body = req.take_body();
    if !body.is_empty() {
        let value: serde_json::Value = serde_json::from_slice(&body)
            .map_err(|e| validation(format!("请求体解析失败：{e}")))?;
        return Ok(value.get("parent_id").and_then(|v| v.as_i64()).unwrap_or(0));
    }
    Ok(0)
}

pub fn ok<T: Serialize>(data: T) -> ApiResult {
    Ok(resp::ok(data))
}

pub fn ok_msg<T: Serialize>(msg: impl Into<String>, data: T) -> ApiResult {
    Ok(resp::ok_msg(msg, data))
}

/// 部分成功时用：`code` 与明细一起返回（批量新增全部失败走 422）。
pub fn with_code<T: Serialize>(code: u16, msg: impl Into<String>, data: T) -> ApiResult {
    Ok(resp::with_code(code, msg, data))
}

/// 给 `Router` 加一组"业务错误直接当响应"的注册方法。
pub trait ApiRouter: Sized {
    fn get_api<F>(self, path: &str, f: F) -> rsboot::Result<Self>
    where
        F: Fn(&mut Request, &Context) -> ApiResult + Send + Sync + 'static;

    fn post_api<F>(self, path: &str, f: F) -> rsboot::Result<Self>
    where
        F: Fn(&mut Request, &Context) -> ApiResult + Send + Sync + 'static;

    fn put_api<F>(self, path: &str, f: F) -> rsboot::Result<Self>
    where
        F: Fn(&mut Request, &Context) -> ApiResult + Send + Sync + 'static;

    fn delete_api<F>(self, path: &str, f: F) -> rsboot::Result<Self>
    where
        F: Fn(&mut Request, &Context) -> ApiResult + Send + Sync + 'static;
}

impl ApiRouter for Router {
    fn get_api<F>(self, path: &str, f: F) -> rsboot::Result<Self>
    where
        F: Fn(&mut Request, &Context) -> ApiResult + Send + Sync + 'static,
    {
        self.get(path, adapt(f))
    }

    fn post_api<F>(self, path: &str, f: F) -> rsboot::Result<Self>
    where
        F: Fn(&mut Request, &Context) -> ApiResult + Send + Sync + 'static,
    {
        self.post(path, adapt(f))
    }

    fn put_api<F>(self, path: &str, f: F) -> rsboot::Result<Self>
    where
        F: Fn(&mut Request, &Context) -> ApiResult + Send + Sync + 'static,
    {
        self.put(path, adapt(f))
    }

    fn delete_api<F>(self, path: &str, f: F) -> rsboot::Result<Self>
    where
        F: Fn(&mut Request, &Context) -> ApiResult + Send + Sync + 'static,
    {
        self.delete(path, adapt(f))
    }
}

/// `Result<_, Response>` → rsboot 需要的 `Result<_, ApiError>`：错误本身就是响应。
fn adapt<F>(
    f: F,
) -> impl Fn(&mut Request, &Context) -> Result<Response, ApiError> + Send + Sync + 'static
where
    F: Fn(&mut Request, &Context) -> ApiResult + Send + Sync + 'static,
{
    move |req, ctx| {
        Ok(match f(req, ctx) {
            Ok(response) | Err(response) => response,
        })
    }
}
