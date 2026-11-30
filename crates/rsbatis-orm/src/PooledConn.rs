use super::*;

/// 借出中的连接。离开作用域自动归还，归还前会把未结束的事务回滚掉。
pub struct PooledConn<'p, D: Driver + Send> {
    pub(crate) pool: &'p Pool<D>,
    pub(crate) conn: Option<D>,
}

impl<D: Driver + Send> PooledConn<'_, D> {
    pub(crate) fn guard(&self) -> &D {
        self.conn.as_ref().expect("PooledConn 已归还，不应再访问")
    }

    pub(crate) fn guard_mut(&mut self) -> &mut D {
        self.conn.as_mut().expect("PooledConn 已归还，不应再访问")
    }
}

impl<D: Driver + Send> Deref for PooledConn<'_, D> {
    type Target = D;
    fn deref(&self) -> &D {
        self.guard()
    }
}

impl<D: Driver + Send> DerefMut for PooledConn<'_, D> {
    fn deref_mut(&mut self) -> &mut D {
        self.guard_mut()
    }
}

impl<D: Driver + Send> Driver for PooledConn<'_, D> {
    fn execute(&mut self, sql: &Sql) -> Result<usize, DriverError> {
        self.guard_mut().execute(sql)
    }

    fn fetch(&mut self, sql: &Sql) -> Result<Vec<Row>, DriverError> {
        self.guard_mut().fetch(sql)
    }

    fn dialect(&self) -> Dialect {
        self.guard().dialect()
    }

    fn supports_returning(&self) -> bool {
        self.guard().supports_returning()
    }

    fn begin(&mut self) -> Result<(), DriverError> {
        self.guard_mut().begin()
    }

    fn commit(&mut self) -> Result<(), DriverError> {
        self.guard_mut().commit()
    }

    fn rollback(&mut self) -> Result<(), DriverError> {
        self.guard_mut().rollback()
    }

    fn execute_batch(&mut self, sql: &str) -> Result<(), DriverError> {
        self.guard_mut().execute_batch(sql)
    }

    fn in_transaction(&self) -> bool {
        self.guard().in_transaction()
    }
}

impl<D: Driver + Send> Drop for PooledConn<'_, D> {
    fn drop(&mut self) {
        let Some(mut conn) = self.conn.take() else {
            return;
        };
        // 归还的连接必须是干净的：带事务回池，下一个借到它的调用方会莫名继承。
        // 这里的回滚失败无处上报（Drop 里 panic 会 abort），只能忽略；
        // 调用方该显式 rollback 才能拿到错误。
        if conn.in_transaction() {
            let _ = conn.rollback();
        }
        if let Ok(mut idle) = self.pool.idle.lock() {
            idle.push(conn);
        }
    }
}
