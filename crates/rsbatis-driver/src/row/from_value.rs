use super::*;

/// 从 [`Value`] 构造 Rust 值。
pub trait FromValue: Sized {
    fn from_value(v: &Value) -> Result<Self, DriverError>;
}

/// 加密列读回来的是**密文**（行为规范 B30）。
///
/// 解密需要密钥，而 `FromValue` 没有密钥的位置 —— 所以解密由调用方
/// 显式做（`EncryptedText::decrypt(key)`）。
impl FromValue for rsbatis_core::crypto::EncryptedText {
    fn from_value(v: &Value) -> Result<Self, DriverError> {
        match v {
            Value::Text(s) => Ok(rsbatis_core::crypto::EncryptedText::from_cipher(s.clone())),
            Value::Null => Err(DriverError::new(
                crate::ErrorKind::TypeMismatch,
                "加密列读回 NULL",
            )),
            other => Err(DriverError::new(
                crate::ErrorKind::TypeMismatch,
                format!("加密列期望字符串，实际读到 {:?}", other),
            )),
        }
    }
}
