//! 查询缓存（跨语言行为规范 B20 / B21）。
//!
//! - **B20 缓存键**：键里必须有 **表名 + 实体类型 + SQL 文本 + 参数值**。
//!   同一张表映射到不同实体类型时不能串数据，所以实体类型是键的一部分。
//! - **B21 写入后失效**：对表的任何写操作（插入 / 更新 / 删除）之后，
//!   该表的**全部**缓存条目失效（不是只失效命中键的那一条）。
//!
//! 缓存放在会话外面（[`crate::pool::Pool`] 之外），由调用方持有并注入会话；
//! 这样多个会话共享同一份缓存，失效也是全局的。

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use rsbatis_driver::Row;

/// 一条缓存条目：结果集 + 写入时刻。
#[derive(Clone, Debug)]
struct CacheEntry {
    rows: Vec<Row>,
    at: Instant,
}

/// 缓存条目：键 → 条目。
type Entries = HashMap<String, CacheEntry>;

/// 查询缓存。
///
/// 默认构造是「关掉缓存」：[`QueryCache::enabled`] 为 `false` 时所有读写都是直通，
/// 调用方不需要为「要不要缓存」写两套代码。
#[derive(Debug, Default)]
pub struct QueryCache {
    inner: Mutex<CacheInner>,
}

#[derive(Debug, Default)]
struct CacheInner {
    enabled: bool,
    /// 键 → 条目
    entries: Entries,
    /// 表名 → 该表用到的键（写入后按表批量失效）
    by_table: HashMap<String, Vec<String>>,
    hits: u64,
    misses: u64,
    /// 容量上限（0 = 不限）。超了淘汰最早写入的一条。
    max_entries: usize,
    /// 存活时间（None = 永不过期）。
    ttl: Option<Duration>,
}

impl QueryCache {
    /// 新建一个缓存。`enabled = false` 时是直通（不缓存）。
    pub fn new(enabled: bool) -> Self {
        Self {
            inner: Mutex::new(CacheInner {
                enabled,
                ..Default::default()
            }),
        }
    }

    /// 设置容量上限（0 = 不限）。超出时淘汰**最早写入**的一条。
    pub fn set_max_entries(&self, max: usize) {
        if let Ok(mut c) = self.inner.lock() {
            c.max_entries = max;
        }
    }

    /// 设置存活时间（`None` = 永不过期）。
    pub fn set_ttl(&self, ttl: Option<Duration>) {
        if let Ok(mut c) = self.inner.lock() {
            c.ttl = ttl;
        }
    }

    /// 是否启用。
    pub fn enabled(&self) -> bool {
        self.inner.lock().map(|c| c.enabled).unwrap_or(false)
    }

    /// 开启 / 关闭。
    pub fn set_enabled(&self, enabled: bool) {
        if let Ok(mut c) = self.inner.lock() {
            c.enabled = enabled;
            if !enabled {
                c.entries.clear();
                c.by_table.clear();
            }
        }
    }

    /// 命中率统计：命中次数 / 总查询次数。
    pub fn stats(&self) -> (u64, u64) {
        self.inner
            .lock()
            .map(|c| (c.hits, c.misses))
            .unwrap_or((0, 0))
    }

    /// 清空全部缓存。
    pub fn clear(&self) {
        if let Ok(mut c) = self.inner.lock() {
            c.entries.clear();
            c.by_table.clear();
        }
    }

    /// 读取。
    pub fn get(&self, key: &str) -> Option<Vec<Row>> {
        let Ok(mut c) = self.inner.lock() else {
            return None;
        };
        if !c.enabled {
            return None;
        }
        // 过期即视为未命中（并顺手删掉）
        let expired = c
            .entries
            .get(key)
            .and_then(|e| c.ttl.map(|ttl| e.at.elapsed() > ttl))
            .unwrap_or(false);
        if expired {
            c.entries.remove(key);
        }
        let found = c.entries.get(key).cloned();
        match found {
            Some(entry) => {
                c.hits += 1;
                Some(entry.rows)
            }
            None => {
                c.misses += 1;
                None
            }
        }
    }

    /// 写入。
    pub fn put(&self, table: &str, key: &str, rows: Vec<Row>) {
        let Ok(mut c) = self.inner.lock() else {
            return;
        };
        if !c.enabled {
            return;
        }
        c.entries.insert(
            key.to_string(),
            CacheEntry {
                rows,
                at: Instant::now(),
            },
        );
        c.by_table
            .entry(table.to_string())
            .or_default()
            .push(key.to_string());
        // 容量上限：超了就淘汰最早写入的一条
        if c.max_entries > 0 {
            while c.entries.len() > c.max_entries {
                let oldest = c
                    .entries
                    .iter()
                    .min_by_key(|(_, e)| e.at)
                    .map(|(k, _)| k.clone());
                match oldest {
                    Some(k) => {
                        c.entries.remove(&k);
                    }
                    None => break,
                }
            }
        }
    }

    /// 让某张表的全部条目失效（行为规范 B21）。
    pub fn invalidate_table(&self, table: &str) {
        let Ok(mut c) = self.inner.lock() else {
            return;
        };
        if let Some(keys) = c.by_table.remove(table) {
            for key in keys {
                c.entries.remove(&key);
            }
        }
    }

    /// 缓存键（行为规范 B20）。
    ///
    /// 键里必须有：表名、**实体类型**、SQL 文本、参数值。
    /// 缺了实体类型，同一张表映射两个实体时就会串数据；
    /// 缺了参数值，`WHERE id = 1` 和 `WHERE id = 2` 会共用一条缓存。
    pub fn key(
        table: &str,
        entity_type: &str,
        sql: &str,
        params: &[rsbatis_core::Value],
    ) -> String {
        let mut key = String::with_capacity(sql.len() + table.len() + entity_type.len() + 16);
        key.push_str(table);
        key.push('|');
        key.push_str(entity_type);
        key.push('|');
        key.push_str(sql);
        key.push('|');
        for (i, p) in params.iter().enumerate() {
            if i > 0 {
                key.push(',');
            }
            key.push_str(&p.to_string());
        }
        key
    }
}
