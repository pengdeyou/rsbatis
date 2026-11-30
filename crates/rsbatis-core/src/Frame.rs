use super::*;

/// `ROWS BETWEEN … AND …`。
///
/// 只建模 `ROWS`（按物理行）不建模 `RANGE`：`RANGE` 依附于"值"排序，遇到重复值、
/// 浮点、日期时边界语义随方言变化，先不做，避免给出看起来对、实际范围不对的窗口。
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub start: FrameBound,
    pub end: FrameBound,
}
