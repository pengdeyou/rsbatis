//! 跨分片排序键（行为规范 B36）。

#[derive(Clone, Debug)]
pub struct SortKey {
    /// 排序列。
    pub column: &'static str,
    /// 是否倒序。
    pub desc: bool,
}
