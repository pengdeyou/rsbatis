//! `StatusValue`：状态切换入参，兼容 `value` / `status` / `enable` 三个键名。

use serde::Deserialize;

/// 状态切换入参：Python 版用 `{"value": 1}`，这里再多认两个别名，方便前端。
#[derive(Debug, Deserialize)]
pub struct StatusValue {
    pub value: Option<i32>,
    pub status: Option<i32>,
    pub enable: Option<i32>,
}

impl StatusValue {
    pub fn pick(&self) -> Option<i32> {
        self.value.or(self.status).or(self.enable)
    }
}
