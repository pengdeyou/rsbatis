use super::*;

/// id 生成失败的原因。目前只有一种：时钟回拨超出容忍范围。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdError {
    /// 时钟回拨了 `backward_ms` 毫秒，超过 `MAX_BACKWARD_MS`。
    ///
    /// 继续发号会让新 id 落进已发过的毫秒区间，可能重号。处理方式是等时钟追上来
    /// （或换一台机器），不要重试到死。
    ClockMovedBackwards {
        /// 回拨的毫秒数。
        backward_ms: i64,
    },
    /// 节点 id 超出 10 位（0..=1023）。
    NodeOutOfRange {
        /// 传进来的节点 id。
        node: u16,
    },
}

impl std::fmt::Display for IdError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IdError::ClockMovedBackwards { backward_ms } => write!(
                f,
                "时钟回拨 {backward_ms}ms（容忍上限 {MAX_BACKWARD_MS}ms），拒绝发号以免重号"
            ),
            IdError::NodeOutOfRange { node } => {
                write!(f, "节点 id {node} 超出 10 位范围（0..=1023）")
            }
        }
    }
}

impl std::error::Error for IdError {}
