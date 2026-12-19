//! 分片路由算法（行为规范 B31）。

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShardRouter {
    /// 取模：`hash % 分片数`。
    Mod,
    /// 哈希后取模（同样确定，但不同键分布更均匀）。
    Hash,
}
