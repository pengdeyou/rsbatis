//! `BatchIds`：`{"ids": [...]}` 批量入参，并负责从 body / 查询串读取 id 列表。

use crate::common::BizError;
use rsboot::Request;
use serde::Deserialize;

/// 批量入参：`{"ids": [1, 2]}`。
#[derive(Debug, Deserialize)]
pub struct BatchIds {
    #[serde(default)]
    pub ids: Vec<i64>,
}

/// 批量删除：优先读 body `{"ids":[...]}`，也兼容 `?ids=1,2,3`（同 Python 版）。
pub fn ids_from_request(req: &mut Request) -> Result<Vec<i64>, BizError> {
    let body = req.take_body();
    if !body.is_empty() {
        let dto: BatchIds = serde_json::from_slice(&body)
            .map_err(|e| BizError::validation(format!("请求体解析失败：{e}")))?;
        if !dto.ids.is_empty() {
            return Ok(dto.ids);
        }
    }

    // 没有 body 时退化成查询串
    let pairs: Vec<(String, String)> = serde_urlencoded::from_str(req.query)
        .map_err(|e| BizError::validation(format!("查询串解析失败：{e}")))?;
    for (key, value) in pairs {
        if key == "ids" {
            let ids = value
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| {
                    s.parse::<i64>()
                        .map_err(|_| BizError::validation(format!("ids 里有非整数：`{s}`")))
                })
                .collect::<Result<Vec<_>, _>>()?;
            if !ids.is_empty() {
                return Ok(ids);
            }
        }
    }

    Err(BizError::validation(
        "缺少 ids：请传 body {\"ids\":[...]} 或 ?ids=1,2",
    ))
}
