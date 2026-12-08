use super::*;

/// 从 Rust 值到 `Value` 的转换。
///
/// 参数位置是 `impl IntoValue<T>`，`T` 是列的值类型。这样 `Column<i64>` 可以接受
/// `i32` 字面量（无损提升），而 `Column<i32>` 不接受 `i64`（可能截断）——把
/// "类型不匹配"变成编译期错误而不是运行期截断。
pub trait IntoValue<T> {
    fn into_value(self) -> Value;
}

impl IntoValue<String> for &str {
    fn into_value(self) -> Value {
        Value::Text(self.to_owned())
    }
}

impl IntoValue<String> for &String {
    fn into_value(self) -> Value {
        Value::Text(self.clone())
    }
}

impl IntoValue<Vec<u8>> for &[u8] {
    fn into_value(self) -> Value {
        Value::Bytes(self.to_vec())
    }
}
