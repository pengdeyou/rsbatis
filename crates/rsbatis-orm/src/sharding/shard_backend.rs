//! 分片后端：把一条语句派发到某个物理分片执行。
//!
//! 两种口径都支持（行为规范 B31）：
//!
//! - **物理表级**（[`TableShards`]）：同一库里的多张物理表 —— Go / Java 口径；
//! - **独立库级**（[`DatabaseShards`]）：一个分片一个连接/库 —— PHP 口径。
//!
//! 路由与合并的语义在 [`crate::sharding::ShardingSession`] 里，两种后端共用，
//! 所以「分片键缺失要报错」「广播要合并」「全局排序在合并后做」这些规则
//! **不会因为换后端而走样**。

use rsbatis_core::Sql;
use rsbatis_driver::{DriverError, Row};

/// 分片后端。
pub trait ShardBackend {
    /// 后端使用的方言。
    fn dialect(&self) -> rsbatis_core::Dialect;

    /// 该分片使用的表名。
    ///
    /// - 物理表级 → 物理表名（`逻辑表_0`）；
    /// - 独立库级 → 逻辑表名（每个库自己一张 `逻辑表`）。
    fn table_for(&self, logical: &'static str, physical: &'static str) -> &'static str;

    /// 在指定分片上执行写语句。
    ///
    /// `build` 接收「该分片应当使用的表名」，返回要执行的 SQL。
    fn execute(
        &mut self,
        shard: u32,
        logical: &'static str,
        physical: &'static str,
        build: &dyn Fn(&'static str) -> Sql,
    ) -> Result<usize, DriverError>;

    /// 在指定分片上执行读语句。
    fn fetch(
        &mut self,
        shard: u32,
        logical: &'static str,
        physical: &'static str,
        build: &dyn Fn(&'static str) -> Sql,
    ) -> Result<Vec<Row>, DriverError>;
}
