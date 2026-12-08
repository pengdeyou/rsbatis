use super::*;

/// 从 [`Value`] 构造 Rust 值。
pub trait FromValue: Sized {
    fn from_value(v: &Value) -> Result<Self, DriverError>;
}
