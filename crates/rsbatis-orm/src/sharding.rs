//! 水平分片（跨语言行为规范 B31~B37）。
//!
//! 分片模型：**物理表级分片**（与 Go / Java 一致）——一张逻辑表拆成
//! `逻辑表_0 … 逻辑表_N` 多张物理表，**逻辑表本身不落数据**。
//!
//! 各条目：
//!
//! - **B31 写入路由**：按分片键路由到目标物理分片；
//!   分片键缺失 → **报错**（不静默写默认分片）；分片键零值是**合法取值**。
//! - **B32 查询命中**：条件带分片键等值 / IN 时只查命中的分片；
//!   OR 组合里的等值条件**不算命中**。
//! - **B33 广播查询**：条件不带分片键时广播到全部分片并合并结果。
//! - **B34 分片计数**：各分片之和（带分片键时只统计命中的分片）。
//! - **B35 条件更新与删除**：带分片键 → 只作用命中的分片；不带 → 广播。
//! - **B36 跨分片全局排序**：合并后全局排序（分片内排序不构成全局有序）。
//! - **B37 跨分片分页**：查询 → 全局排序 → 切片；总数是全部匹配行数。

use std::collections::BTreeMap;

use rsbatis_core::{Entity, Value};

use crate::from_row::FromRow;
use crate::page::{Page, PageRequest};

mod database_shards;
mod shard_backend;
mod shard_filter;
mod shard_router;
mod sharded_table;
mod sort_key;
mod table_shards;

pub use self::database_shards::DatabaseShards;
pub use self::shard_backend::ShardBackend;
pub use self::shard_filter::ShardFilter;
pub use self::shard_router::ShardRouter;
pub use self::sharded_table::ShardedTable;
pub use self::sort_key::SortKey;
pub use self::table_shards::TableShards;

impl SortKey {
    /// 升序键。
    pub fn asc(column: &'static str) -> Self {
        Self {
            column,
            desc: false,
        }
    }

    /// 降序键。
    pub fn desc(column: &'static str) -> Self {
        Self { column, desc: true }
    }
}

/// 分片会话：把语句派发到分片后端（物理表级或独立库级）。
///
/// 路由、合并、排序、分页的语义都在这里，**与后端无关**——
/// 换后端只换「一句话发到哪个库、哪张表」。
pub struct ShardingSession<B: ShardBackend> {
    backend: B,
    tables: Vec<ShardedTable>,
}

impl<B: ShardBackend> ShardingSession<B> {
    /// 新建分片会话。
    pub fn new(backend: B, tables: Vec<ShardedTable>) -> Self {
        Self { backend, tables }
    }

    /// 后端（需要直接操作分片时用）。
    pub fn backend(&mut self) -> &mut B {
        &mut self.backend
    }

    /// 方言。
    fn dialect(&self) -> rsbatis_core::Dialect {
        self.backend.dialect()
    }

    /// 逻辑表配置。
    fn table_of(&self, logical: &str) -> Option<&ShardedTable> {
        self.tables.iter().find(|t| t.logical == logical)
    }

    /// 取出实体里某列的值（分片键）。
    fn column_value<E: Entity>(model: &E, column: &str) -> Option<Value> {
        let mut cols: Vec<(&'static str, Value)> = Vec::new();
        model.column_values(&mut cols);
        cols.into_iter().find(|(c, _)| *c == column).map(|(_, v)| v)
    }

    // ---------- B31 写入路由 ----------

    /// 写入：按分片键路由到目标物理分片。
    ///
    /// 分片键缺失 → **报错**（不静默写默认分片）。
    pub fn insert<E: Entity>(&mut self, model: &E) -> Result<i64, rsbatis_driver::DriverError> {
        let table = self
            .table_of(E::TABLE)
            .ok_or_else(|| {
                rsbatis_driver::DriverError::new(
                    rsbatis_driver::ErrorKind::Other,
                    format!("{} 没有配置分片", E::TABLE),
                )
            })?
            .clone();
        let key = Self::column_value(model, table.shard_key).ok_or_else(|| {
            rsbatis_driver::DriverError::new(
                rsbatis_driver::ErrorKind::Other,
                format!(
                    "{} 的分片键 `{}` 缺失：没有分片键就不能路由，不能静默写默认分片",
                    E::TABLE,
                    table.shard_key
                ),
            )
        })?;
        let shard = table.route(&key);
        let physical = table.physical_table(shard);

        let mut cols: Vec<(&'static str, Value)> = Vec::new();
        model.column_values(&mut cols);
        let dialect = self.dialect();
        let affected = self.backend.execute(shard, table.logical, physical, &|t| {
            let mut stmt = rsbatis_core::insert::<E>().set_table(t);
            for (col, value) in &cols {
                stmt = stmt.set_raw(col, value.clone());
            }
            stmt.build(dialect)
        })?;
        Ok(affected as i64)
    }

    // ---------- B32 / B33 查询 ----------

    /// 查询原始行：带分片键只查命中的分片，否则广播全部分片并合并结果。
    pub fn find_rows<T: Entity>(
        &mut self,
        filter: &ShardFilter,
    ) -> Result<Vec<rsbatis_driver::Row>, rsbatis_driver::DriverError> {
        let table = self.require_table(T::TABLE)?;
        let shards = filter.hit_shards(&table);
        let dialect = self.dialect();
        let mut out: Vec<rsbatis_driver::Row> = Vec::new();
        for shard in shards {
            let physical = table.physical_table(shard);
            let rows = self.backend.fetch(shard, table.logical, physical, &|t| {
                let mut stmt = rsbatis_core::SelectStmt::new(t).columns(T::COLUMNS.to_vec());
                if let Some(cond) = &filter.condition {
                    stmt = stmt.filter(cond.clone());
                }
                stmt.build(dialect)
            })?;
            out.extend(rows);
        }
        Ok(out)
    }

    // ---------- B34 分片计数 ----------

    /// 计数：各分片之和（带分片键时只统计命中的分片）。
    pub fn count<T: Entity>(
        &mut self,
        filter: &ShardFilter,
    ) -> Result<u64, rsbatis_driver::DriverError> {
        let table = self.require_table(T::TABLE)?;
        let shards = filter.hit_shards(&table);
        let dialect = self.dialect();
        let mut total = 0u64;
        for shard in shards {
            let physical = table.physical_table(shard);
            let rows = self.backend.fetch(shard, table.logical, physical, &|t| {
                let mut stmt = rsbatis_core::SelectStmt::new(t).columns(T::COLUMNS.to_vec());
                if let Some(cond) = &filter.condition {
                    stmt = stmt.filter(cond.clone());
                }
                stmt.build_count(dialect)
            })?;
            if let Some(row) = rows.first() {
                total += row.get::<i64>(0).unwrap_or(0) as u64;
            }
        }
        Ok(total)
    }

    // ---------- B35 条件更新与删除 ----------

    /// 条件更新：带分片键只作用命中的分片，否则广播；返回各分片之和。
    pub fn update_where<T: Entity>(
        &mut self,
        sets: Vec<(&'static str, Value)>,
        filter: &ShardFilter,
    ) -> Result<usize, rsbatis_driver::DriverError> {
        let table = self.require_table(T::TABLE)?;
        let shards = filter.hit_shards(&table);
        let dialect = self.dialect();
        let mut affected = 0usize;
        for shard in shards {
            let physical = table.physical_table(shard);
            affected += self.backend.execute(shard, table.logical, physical, &|t| {
                let mut stmt = rsbatis_core::update::<T>().set_table(t);
                for (col, value) in &sets {
                    stmt = stmt.set_raw(col, value.clone());
                }
                if let Some(cond) = &filter.condition {
                    stmt = stmt.filter(cond.clone());
                }
                stmt.build(dialect)
            })?;
        }
        Ok(affected)
    }

    /// 条件删除：带分片键只作用命中的分片，否则广播；返回各分片之和。
    pub fn delete_where<T: Entity>(
        &mut self,
        filter: &ShardFilter,
    ) -> Result<usize, rsbatis_driver::DriverError> {
        let table = self.require_table(T::TABLE)?;
        let shards = filter.hit_shards(&table);
        let dialect = self.dialect();
        let mut affected = 0usize;
        for shard in shards {
            let physical = table.physical_table(shard);
            affected += self.backend.execute(shard, table.logical, physical, &|t| {
                let mut stmt = rsbatis_core::delete::<T>().set_table(t);
                if let Some(cond) = &filter.condition {
                    stmt = stmt.filter(cond.clone());
                }
                stmt.build(dialect)
            })?;
        }
        Ok(affected)
    }

    // ---------- B36 / B37 全局排序与分页 ----------

    /// 查询并映射成实体：带分片键只查命中的分片，否则广播全部分片。
    pub fn find<T: FromRow + Entity>(
        &mut self,
        filter: &ShardFilter,
    ) -> Result<Vec<T>, rsbatis_driver::DriverError> {
        let rows = self.find_rows::<T>(filter)?;
        rows.iter()
            .map(T::from_row)
            .collect::<Result<Vec<T>, rsbatis_driver::DriverError>>()
    }

    /// 跨分片全局排序：合并后按排序键排序。
    ///
    /// 分片内排序不构成全局有序，所以排序一定放在合并之后。
    /// 排序列不存在 → **报错**（不静默忽略）。
    pub fn find_sorted<T: FromRow + Entity>(
        &mut self,
        filter: &ShardFilter,
        sort_keys: &[SortKey],
    ) -> Result<Vec<T>, rsbatis_driver::DriverError> {
        let rows = self.find_rows::<T>(filter)?;
        let sorted = sort_rows(rows, sort_keys)?;
        sorted
            .iter()
            .map(T::from_row)
            .collect::<Result<Vec<T>, rsbatis_driver::DriverError>>()
    }

    /// 跨分片分页：查询 → 全局排序 → 切片；总数是全部匹配行数。
    pub fn paginate<T: FromRow + Entity>(
        &mut self,
        filter: &ShardFilter,
        sort_keys: &[SortKey],
        req: PageRequest,
    ) -> Result<Page<T>, rsbatis_driver::DriverError> {
        let rows = self.find_rows::<T>(filter)?;
        let total = rows.len() as u64;
        let sorted = sort_rows(rows, sort_keys)?;
        let offset = req.offset()?;
        let size = req.size;
        let items: Vec<T> = sorted
            .iter()
            .map(T::from_row)
            .collect::<Result<Vec<T>, rsbatis_driver::DriverError>>()?;
        let items = items
            .into_iter()
            .skip(offset as usize)
            .take(size as usize)
            .collect();
        Ok(Page {
            items,
            total,
            page: req.page,
            size: req.size,
        })
    }

    /// 取逻辑表的配置（缺配置 → 报错）。
    fn require_table(&self, logical: &str) -> Result<ShardedTable, rsbatis_driver::DriverError> {
        self.table_of(logical).cloned().ok_or_else(|| {
            rsbatis_driver::DriverError::new(
                rsbatis_driver::ErrorKind::Other,
                format!("{} 没有配置分片", logical),
            )
        })
    }
}

/// 按排序键排序（跨分片全局排序，行为规范 B36）。
///
/// 比较规则：数值按大小、字符串按字典序。**排序列不存在 → 报错**。
fn sort_rows(
    rows: Vec<rsbatis_driver::Row>,
    sort_keys: &[SortKey],
) -> Result<Vec<rsbatis_driver::Row>, rsbatis_driver::DriverError> {
    if sort_keys.is_empty() {
        return Ok(rows);
    }
    // 先把每行的排序列取出来（缺失 → 报错）
    let mut keyed: Vec<(BTreeMap<&'static str, Value>, rsbatis_driver::Row)> =
        Vec::with_capacity(rows.len());
    for row in rows {
        let mut map = BTreeMap::new();
        for key in sort_keys {
            let value = row.get_by_name::<Value>(key.column).map_err(|_| {
                rsbatis_driver::DriverError::new(
                    rsbatis_driver::ErrorKind::Other,
                    format!("排序列 `{}` 不存在", key.column),
                )
            })?;
            map.insert(key.column, value);
        }
        keyed.push((map, row));
    }
    keyed.sort_by(|a, b| {
        for key in sort_keys {
            let ord = compare_values(&a.0[key.column], &b.0[key.column]);
            let ord = if key.desc { ord.reverse() } else { ord };
            if ord != std::cmp::Ordering::Equal {
                return ord;
            }
        }
        std::cmp::Ordering::Equal
    });
    Ok(keyed.into_iter().map(|(_, row)| row).collect())
}

/// 值比较：数值按大小、字符串按字典序。
fn compare_values(a: &Value, b: &Value) -> std::cmp::Ordering {
    match (a, b) {
        (Value::I64(x), Value::I64(y)) => x.cmp(y),
        (Value::I32(x), Value::I32(y)) => x.cmp(y),
        (Value::F64(x), Value::F64(y)) => x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal),
        (Value::Text(x), Value::Text(y)) => x.cmp(y),
        _ => format!("{:?}", a).cmp(&format!("{:?}", b)),
    }
}
