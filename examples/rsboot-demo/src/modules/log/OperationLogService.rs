//! `OperationLog` 服务：默认 CRUD 全部来自 `CrudService`，本模块没有额外规则。
//!
//! 需要跨表校验或级联时，在这里覆盖 `CrudService` 的钩子
//! （`before_create` / `before_write` / `before_delete` / `delete`），
//! 或者像 Python 的 `XxxService(db)` 那样挂自定义方法。

use super::OperationLog;
use crate::common::CrudService;
use rsbatis::{Engine, Session};

/// 模块自定义方法（绑定关系、树查询等）的载体；通用 CRUD 不经过它。
pub struct OperationLogService<'a> {
    pub db: &'a mut Session<Engine>,
}

impl<'a> OperationLogService<'a> {
    pub fn new(db: &'a mut Session<Engine>) -> Self {
        Self { db }
    }
}

impl CrudService for OperationLog {}
