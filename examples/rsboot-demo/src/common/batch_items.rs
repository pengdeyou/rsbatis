//! `BatchItems`：`{"items": [{...}]}` 批量新增入参。

use serde::Deserialize;
use serde_json::Value;

/// 批量新增：`{"items": [{...}, {...}]}`，逐条独立校验，返回每条的成功/失败。
#[derive(Debug, Deserialize)]
pub struct BatchItems {
    #[serde(default)]
    pub items: Vec<Value>,
}
