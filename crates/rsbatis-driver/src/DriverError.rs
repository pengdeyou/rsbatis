//! 驱动错误。
//!
//! 设计原则：错误必须**可分类**。上层（`Session`）要据此决定"重试 / 转换 /
//! 向上抛"，而不是靠字符串匹配。这也是 03 文档里"错误码归一化"任务的入口：
//! 唯一键冲突在 PG 是 `23505`、MySQL 是 `1062`、SQLite 是
//! `SQLITE_CONSTRAINT_UNIQUE`，归一到 [`ErrorKind::UniqueViolation`]。

#[path = "ErrorKind.rs"]
pub mod error_kind;
pub use error_kind::ErrorKind;

use std::fmt;

#[derive(Clone, Debug)]
pub struct DriverError {
    pub kind: ErrorKind,
    pub message: String,
}

impl DriverError {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn sql(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Sql, message)
    }

    pub fn type_mismatch(expected: &str, got: &str) -> Self {
        Self::new(
            ErrorKind::TypeMismatch,
            format!("期望 {expected}，实际读到 {got}"),
        )
    }

    pub fn out_of_range(value: impl fmt::Display, target: &str) -> Self {
        Self::new(
            ErrorKind::OutOfRange,
            format!("值 {value} 超出 {target} 的表示范围"),
        )
    }

    pub fn column_not_found(name: &str) -> Self {
        Self::new(
            ErrorKind::ColumnNotFound,
            format!("结果集中没有列 `{name}`"),
        )
    }

    pub fn is_unique_violation(&self) -> bool {
        self.kind == ErrorKind::UniqueViolation
    }
}

impl fmt::Display for DriverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind.as_str(), self.message)
    }
}

impl std::error::Error for DriverError {}
