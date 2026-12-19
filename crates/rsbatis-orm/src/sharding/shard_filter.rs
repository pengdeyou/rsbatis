//! 分片查询条件（行为规范 B32 / B33）。

use rsbatis_core::{Expr, Value};

use super::sharded_table::ShardedTable;

#[derive(Clone, Debug, Default)]
pub struct ShardFilter {
    /// 分片键的取值集合。**空 → 广播到全部分片**；
    /// 多个值 → 路由到对应分片并去重。
    pub shard_key_values: Vec<Value>,
    /// 附加条件（作用在每个命中的分片上）。
    pub condition: Option<Expr>,
}

impl ShardFilter {
    /// 不带分片键的条件（广播）。
    pub fn broadcast() -> Self {
        Self::default()
    }

    /// 带分片键等值条件（只查命中的分片）。
    pub fn by_shard_key(value: Value) -> Self {
        Self {
            shard_key_values: vec![value],
            condition: None,
        }
    }

    /// 带分片键 IN 条件。
    pub fn by_shard_keys(values: Vec<Value>) -> Self {
        Self {
            shard_key_values: values,
            condition: None,
        }
    }

    /// 附加普通条件。
    pub fn with_condition(mut self, condition: Expr) -> Self {
        self.condition = Some(condition);
        self
    }

    /// 命中的分片（去重后按序号升序）。
    ///
    /// 广播时返回全部分片。**OR 组合里的等值条件不算命中**——
    /// 调用方只把「顶层 AND 的分片键等值条件」放进 `shard_key_values`。
    pub(super) fn hit_shards(&self, table: &ShardedTable) -> Vec<u32> {
        if self.shard_key_values.is_empty() {
            return (0..table.count()).collect();
        }
        let mut shards: Vec<u32> = self
            .shard_key_values
            .iter()
            .map(|v| table.route(v))
            .collect();
        shards.sort_unstable();
        shards.dedup();
        shards
    }
}
