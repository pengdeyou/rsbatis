//! `RoleMenu` 服务：关系表只需默认 CRUD；批量绑定在各主模块的 Service 里做。

use super::RoleMenu;
use crate::common::CrudService;
use rsbatis::{Engine, Session};

pub struct RoleMenuService<'a> {
    pub db: &'a mut Session<Engine>,
}

impl<'a> RoleMenuService<'a> {
    pub fn new(db: &'a mut Session<Engine>) -> Self {
        Self { db }
    }
}

impl CrudService for RoleMenu {}
