//! 统一响应体：`{code, msg, data}`。
//!
//! 形状与 fastapi-demo 逐字节一致（`code` 是 HTTP 状态码数字、`data` 恒存在，
//! 没有数据时为 `null`），便于前端 / 网关在两边无感切换。
//!
//! ## 为什么不用 rsboot 的 `Res`
//!
//! rsboot 的 `Res` 用 `message` 作键，且只在打开 `http.envelope` 时才包装；
//! 示例项目要复刻 Python 版的 `msg` 键与"全站统一"语义，所以自己在控制器边界
//! 造响应。业务错误、提取器错误（422）、批量结果都走这一个出口。

use crate::common::{BizError, BizResult};
use rsboot::{ApiError, Context, Response, Status};
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Serialize)]
struct Envelope {
    code: u16,
    msg: String,
    data: Value,
}

fn build(code: u16, msg: impl Into<String>, data: Value) -> Response {
    let body = Envelope {
        code,
        msg: msg.into(),
        data,
    };
    match serde_json::to_vec(&body) {
        Ok(bytes) => Response::json_owned(bytes, Status(code)),
        // 序列化失败只可能是控制器塞进了不可序列化的东西，按 500 兜底
        Err(e) => {
            eprintln!("[resp] 序列化失败：{e}");
            let fallback = json!({"code":500,"msg":"服务内部异常","data":null});
            Response::json_owned(
                fallback.to_string().into_bytes(),
                Status::INTERNAL_SERVER_ERROR,
            )
        }
    }
}

/// `{"code":200,"msg":"success","data":...}`
pub fn ok<T: Serialize>(data: T) -> Response {
    match serde_json::to_value(data) {
        Ok(v) => build(200, "success", v),
        Err(e) => build(500, format!("响应序列化失败：{e}"), Value::Null),
    }
}

/// 带提示语的 200。
pub fn ok_msg<T: Serialize>(msg: impl Into<String>, data: T) -> Response {
    let msg = msg.into();
    match serde_json::to_value(data) {
        Ok(v) => build(200, msg, v),
        Err(e) => build(500, format!("响应序列化失败：{e}"), Value::Null),
    }
}

/// 任意 code/msg/data：批量操作部分成功时用（`code` 422 + 明细）。
pub fn with_code<T: Serialize>(code: u16, msg: impl Into<String>, data: T) -> Response {
    let msg = msg.into();
    match serde_json::to_value(data) {
        Ok(v) => build(code, msg, v),
        Err(e) => build(500, format!("响应序列化失败：{e}"), Value::Null),
    }
}

/// 业务错误：HTTP 状态码 = `code`，与 FastAPI 的 `status_code=exc.code` 一致。
pub fn fail(e: &BizError) -> Response {
    build(e.code, e.msg.clone(), Value::Null)
}

/// 提取器 / 框架层的错误（路径参数类型不对、body 解析失败）也收进同一形状。
///
/// `data` 保留 FastAPI 风格的 `loc/msg/type`，排查时仍然知道是哪个字段错了。
pub fn fail_api(e: ApiError) -> Response {
    let (where_, name) = e
        .loc
        .clone()
        .unwrap_or_else(|| ("request".to_string(), String::new()));
    let kind = e.kind.clone().unwrap_or_else(|| "value_error".to_string());
    let detail = json!([{ "loc": [where_, name], "msg": e.detail, "type": kind }]);
    build(e.status.0, "参数校验失败", detail)
}

/// 分页返回结构：`total / pageNo / pageSize / list`。
#[derive(Serialize)]
pub struct PageOut<T> {
    pub total: u64,
    #[serde(rename = "pageNo")]
    pub page_no: u64,
    #[serde(rename = "pageSize")]
    pub page_size: u64,
    pub list: Vec<T>,
}

impl<T> PageOut<T> {
    pub fn new(total: u64, page_no: u64, page_size: u64, list: Vec<T>) -> Self {
        Self {
            total,
            page_no,
            page_size,
            list,
        }
    }
}

/// 在默认库上跑一段业务代码，并把 `BizError` / 框架错误统一成 `BizError`。
///
/// `Context::with_db` 的闭包必须返回 `rsboot::Result`，而业务层返回的是
/// `BizResult`。这里用一个槽把业务错误"抬"过闭包边界：闭包内先存进 `slot`，
/// 再返回一个占位的框架错误，外层看槽里有没有值来判断真实结果。
pub fn with_db<T>(
    ctx: &Context,
    f: impl FnOnce(&mut rsbatis::Session<rsbatis::Engine>) -> BizResult<T>,
) -> BizResult<T> {
    let mut slot: Option<BizError> = None;
    let result = ctx.with_db(|db| match f(db) {
        Ok(v) => Ok(v),
        Err(e) => {
            slot = Some(e);
            Err(rsboot::Error::Missing("business".to_string()))
        }
    });

    match result {
        Ok(v) => Ok(v),
        Err(rsboot::Error::Driver(e)) => Err(BizError::from_db(e)),
        Err(_) if slot.is_some() => Err(slot.take().expect("已检查")),
        Err(e) => {
            eprintln!("[db] {e}");
            Err(BizError::internal("服务内部异常"))
        }
    }
}
