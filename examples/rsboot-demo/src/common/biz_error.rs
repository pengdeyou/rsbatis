//! `BizError`：业务异常与 `BizResult`，Service 抛出、Controller 翻译成响应体。
//!
//! 与 Python 版 `common/exception.py` 的区别只有一个：Rust 不能"抛出"，所以
//! Service 的方法统一返回 `Result<T, BizError>`，`?` 就是 Python 的 `raise`。

use std::fmt;

/// 可预期的业务错误。`code` 同时是 HTTP 状态码与响应体里的 `code`，
/// 与 fastapi-demo 的 `{"code":404,"msg":"..."}` 完全同口径。
#[derive(Debug, Clone)]
pub struct BizError {
    pub code: u16,
    pub msg: String,
}

impl BizError {
    pub fn new(code: u16, msg: impl Into<String>) -> Self {
        Self {
            code,
            msg: msg.into(),
        }
    }

    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self::new(400, msg)
    }

    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self::new(401, msg)
    }

    pub fn forbidden(msg: impl Into<String>) -> Self {
        Self::new(403, msg)
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::new(404, msg)
    }

    pub fn conflict(msg: impl Into<String>) -> Self {
        Self::new(409, msg)
    }

    pub fn validation(msg: impl Into<String>) -> Self {
        Self::new(422, msg)
    }

    /// 服务内部异常：真实原因进日志，响应只给笼统的一句话（与 Flask/FastAPI 侧一致）。
    pub fn internal(msg: impl Into<String>) -> Self {
        Self::new(500, msg)
    }

    /// 数据库错误 → 业务错误。唯一/非空约束兜底成 409，其余 500 且不泄露 SQL。
    pub fn from_db(e: rsbatis::DriverError) -> Self {
        use rsbatis::ErrorKind;
        match e.kind {
            ErrorKind::UniqueViolation => Self::conflict("数据冲突：唯一约束校验失败"),
            ErrorKind::ConstraintViolation | ErrorKind::ForeignKeyViolation => {
                Self::conflict("数据冲突：约束校验失败")
            }
            _ => {
                eprintln!("[db] {:?}: {}", e.kind, e.message);
                Self::internal("服务内部异常")
            }
        }
    }

    /// 参数校验失败（带字段名），对应 Python 里 `BizException(422, ...)`。
    pub fn field(json_name: &str, msg: impl fmt::Display) -> Self {
        Self::validation(format!("字段 {json_name} 不合法：{msg}"))
    }
}

impl fmt::Display for BizError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code, self.msg)
    }
}

impl std::error::Error for BizError {}

/// 业务别名：Service 层的返回类型。
pub type BizResult<T> = Result<T, BizError>;
