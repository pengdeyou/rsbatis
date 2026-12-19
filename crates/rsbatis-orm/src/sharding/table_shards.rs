//! 物理表级分片后端（Go / Java 口径）。

use rsbatis_core::Sql;
use rsbatis_driver::{Driver, DriverError, Row};

use crate::session::Session;

use super::shard_backend::ShardBackend;

pub struct TableShards<D: Driver> {
    session: Session<D>,
}

impl<D: Driver> TableShards<D> {
    /// 用一个会话承载全部分片（物理表都在同一个库里）。
    pub fn new(session: Session<D>) -> Self {
        Self { session }
    }

    /// 底层会话。
    pub fn session(&mut self) -> &mut Session<D> {
        &mut self.session
    }
}

impl<D: Driver> ShardBackend for TableShards<D> {
    fn dialect(&self) -> rsbatis_core::Dialect {
        self.session.dialect()
    }

    fn table_for(&self, _logical: &'static str, physical: &'static str) -> &'static str {
        physical
    }

    fn execute(
        &mut self,
        _shard: u32,
        logical: &'static str,
        physical: &'static str,
        build: &dyn Fn(&'static str) -> Sql,
    ) -> Result<usize, DriverError> {
        let table = self.table_for(logical, physical);
        let sql = build(table);
        self.session.execute(sql)
    }

    fn fetch(
        &mut self,
        _shard: u32,
        logical: &'static str,
        physical: &'static str,
        build: &dyn Fn(&'static str) -> Sql,
    ) -> Result<Vec<Row>, DriverError> {
        let table = self.table_for(logical, physical);
        let sql = build(table);
        self.session.fetch(sql)
    }
}
