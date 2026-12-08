//! `UserDept` 服务：关系表只需默认 CRUD；批量绑定在各主模块的 Service 里做。

use super::UserDept;
use crate::common::CrudService;
use rsbatis::{Engine, Session};

pub struct UserDeptService<'a> {
    pub db: &'a mut Session<Engine>,
}

impl<'a> UserDeptService<'a> {
    pub fn new(db: &'a mut Session<Engine>) -> Self {
        Self { db }
    }
}

impl CrudService for UserDept {}
