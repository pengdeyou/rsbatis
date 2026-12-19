//! 分片表配置（行为规范 B31）。

use rsbatis_core::Value;

use super::shard_router::ShardRouter;

///
/// 物理表名由调用方给出（`'static` 字符串）：核心层的语句表名是
/// `&'static str`，所以物理表名也必须是静态的。
#[derive(Clone, Debug)]
pub struct ShardedTable {
    /// 逻辑表名（与实体表名一致）。
    pub logical: &'static str,
    /// 物理表名（按分片序号排列）。
    pub physical_tables: Vec<&'static str>,
    /// 分片键列名。
    pub shard_key: &'static str,
    /// 路由算法。
    pub router: ShardRouter,
}

impl ShardedTable {
    /// 新的分片表配置（默认取模路由）。
    pub fn new(
        logical: &'static str,
        physical_tables: Vec<&'static str>,
        shard_key: &'static str,
    ) -> Self {
        Self {
            logical,
            physical_tables,
            shard_key,
            router: ShardRouter::Mod,
        }
    }

    /// 换路由算法。
    pub fn with_router(mut self, router: ShardRouter) -> Self {
        self.router = router;
        self
    }

    /// 分片数。
    pub fn count(&self) -> u32 {
        self.physical_tables.len() as u32
    }

    /// 物理表名（按分片序号）。
    pub fn physical_table(&self, shard: u32) -> &'static str {
        self.physical_tables[shard as usize]
    }

    /// 按分片键值算目标分片。
    ///
    /// 分片键**零值是合法取值**（按算法路由，不等于「缺少分片键」）。
    pub fn route(&self, value: &Value) -> u32 {
        let key = match value {
            Value::I64(v) => *v as u64,
            Value::I32(v) => *v as u64,
            Value::F64(v) => v.to_bits(),
            Value::Text(s) => hash_bytes(s.as_bytes()),
            Value::Bool(b) => *b as u64,
            other => hash_bytes(format!("{:?}", other).as_bytes()),
        };
        let count = self.count().max(1) as u64;
        match self.router {
            ShardRouter::Mod => (key % count) as u32,
            ShardRouter::Hash => (hash_bytes(&key.to_le_bytes()) % count) as u32,
        }
    }
}

/// FNV-1a 哈希（确定性，跨进程稳定）。
fn hash_bytes(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in data {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    hash
}
