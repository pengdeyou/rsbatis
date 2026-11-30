//! `RoleButton` 服务：关系表只需默认 CRUD；批量绑定在各主模块的 Service 里做。

use super::RoleButton;
use crate::common::CrudService;
use rsbatis::{Engine, Session};

pub struct RoleButtonService<'a> {
    pub db: &'a mut Session<Engine>,
}

impl<'a> RoleButtonService<'a> {
    pub fn new(db: &'a mut Session<Engine>) -> Self {
        Self { db }
    }
}

impl CrudService for RoleButton {}
