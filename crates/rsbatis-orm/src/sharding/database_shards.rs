//! 独立库级分片后端（PHP 口径）。

use rsbatis_core::Sql;
use rsbatis_driver::{Driver, DriverError, Row};

use crate::session::Session;

use super::shard_backend::ShardBackend;

pub struct DatabaseShards<D: Driver> {
    sessions: Vec<Session<D>>,
}

impl<D: Driver> DatabaseShards<D> {
    /// 每个分片一个会话（通常是不同的数据库连接）。
    pub fn new(sessions: Vec<Session<D>>) -> Self {
        Self { sessions }
    }

    /// 分片数。
    pub fn count(&self) -> u32 {
        self.sessions.len() as u32
    }

    /// 取某个分片的会话。
    pub fn session_mut(&mut self, shard: u32) -> Option<&mut Session<D>> {
        self.sessions.get_mut(shard as usize)
    }
}

impl<D: Driver> ShardBackend for DatabaseShards<D> {
    fn dialect(&self) -> rsbatis_core::Dialect {
        self.sessions
            .first()
            .map(|s| s.dialect())
            .unwrap_or(rsbatis_core::Dialect::Sqlite)
    }

    fn table_for(&self, logical: &'static str, _physical: &'static str) -> &'static str {
        logical
    }

    fn execute(
        &mut self,
        shard: u32,
        logical: &'static str,
        physical: &'static str,
        build: &dyn Fn(&'static str) -> Sql,
    ) -> Result<usize, DriverError> {
        let table = self.table_for(logical, physical);
        let sql = build(table);
        let session = self.sessions.get_mut(shard as usize).ok_or_else(|| {
            DriverError::new(
                rsbatis_driver::ErrorKind::Other,
                format!("分片 {} 没有对应的连接", shard),
            )
        })?;
        session.execute(sql)
    }

    fn fetch(
        &mut self,
        shard: u32,
        logical: &'static str,
        physical: &'static str,
        build: &dyn Fn(&'static str) -> Sql,
    ) -> Result<Vec<Row>, DriverError> {
        let table = self.table_for(logical, physical);
        let sql = build(table);
        let session = self.sessions.get_mut(shard as usize).ok_or_else(|| {
            DriverError::new(
                rsbatis_driver::ErrorKind::Other,
                format!("分片 {} 没有对应的连接", shard),
            )
        })?;
        session.fetch(sql)
    }
}
