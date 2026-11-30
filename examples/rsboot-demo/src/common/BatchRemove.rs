//! `BatchRemove`：批量删除结果 `{"success": n, "notFound": [...]}`。

use serde::Serialize;

/// 批量删除结果：与 Python 版同形 `{"success": n, "notFound": [...]}`。
#[derive(Debug, Clone, Serialize)]
pub struct BatchRemove {
    pub success: usize,
    #[serde(rename = "notFound")]
    pub not_found: Vec<i64>,
}
