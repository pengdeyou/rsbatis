use super::*;

/// RAII 事务包装。
///
/// **Drop 时会尝试回滚，且回滚失败被吞掉**——这不是偷懒：`Drop` 里 panic 会
/// 在 unwinding 期间造成 double panic 直接 abort。需要确认回滚结果时，请显式调用
/// `rollback()`，它会返回错误。
pub struct Transaction<'a, D: Driver> {
    pub(crate) session: &'a mut Session<D>,
    pub(crate) finished: bool,
}

impl<'a, D: Driver> Transaction<'a, D> {
    /// 事务内的 `explain`（只会渲染，不参与事务）。
    pub fn explain(&self, stmt: &impl ToSql) -> rsbatis_core::Sql {
        self.session.explain(stmt)
    }

    pub fn execute(&mut self, stmt: impl ToSql) -> Result<usize, DriverError> {
        self.session.execute(stmt)
    }

    /// 事务内执行多语句脚本（迁移的 DDL 走这里）。
    pub fn execute_batch(&mut self, sql: &str) -> Result<(), DriverError> {
        self.session.execute_batch(sql)
    }

    /// 事务内的对象式插入（`Session::add` 的转发）。
    pub fn add<E: rsbatis_core::Entity>(&mut self, model: &E) -> Result<usize, DriverError> {
        self.session.add(model)
    }

    /// 事务内的批量对象式插入。
    pub fn add_all<E: rsbatis_core::Entity>(&mut self, models: &[E]) -> Result<usize, DriverError> {
        self.session.add_all(models)
    }

    /// 事务内的 upsert。
    /// 事务内插入并取回主键（转发到 `Session::insert`，同一个连接）。
    pub fn insert<E: rsbatis_core::Entity>(&mut self, model: &E) -> Result<i64, DriverError> {
        self.session.insert(model)
    }

    pub fn save<E: rsbatis_core::Entity>(&mut self, model: &E) -> Result<usize, DriverError> {
        self.session.save(model)
    }

    pub fn fetch(&mut self, stmt: impl ToSql) -> Result<Vec<Row>, DriverError> {
        self.session.fetch(stmt)
    }

    pub fn first(&mut self, stmt: impl ToSql) -> Result<Option<Row>, DriverError> {
        self.session.first(stmt)
    }

    pub fn all<T: FromRow>(&mut self, stmt: impl ToSql) -> Result<Vec<T>, DriverError> {
        self.session.all(stmt)
    }

    pub fn one<T: FromRow>(&mut self, stmt: impl ToSql) -> Result<Option<T>, DriverError> {
        self.session.one(stmt)
    }

    pub fn commit(mut self) -> Result<(), DriverError> {
        // 提交失败时不标 finished：让 Drop 再尝试回滚，符合"提交失败即视为未提交"
        self.session.driver.commit()?;
        self.finished = true;
        self.session.in_tx = false;
        Ok(())
    }

    pub fn rollback(mut self) -> Result<(), DriverError> {
        self.session.driver.rollback()?;
        self.finished = true;
        self.session.in_tx = false;
        Ok(())
    }
}

impl<D: Driver> Drop for Transaction<'_, D> {
    fn drop(&mut self) {
        if !self.finished {
            // 故意忽略错误：见结构体文档
            let _ = self.session.driver.rollback();
            self.session.in_tx = false;
        }
    }
}
