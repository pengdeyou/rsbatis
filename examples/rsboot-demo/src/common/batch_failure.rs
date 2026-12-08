//! `BatchFailure`：批量接口里单条失败的原因。

use serde::Serialize;

/// 逐条结果：批量接口里"第几条失败了、为什么"。
#[derive(Debug, Clone, Serialize)]
pub struct BatchFailure {
    pub index: usize,
    pub code: u16,
    pub msg: String,
}
