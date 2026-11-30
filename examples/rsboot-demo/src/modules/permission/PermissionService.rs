//! `Permission` 服务：casbin 策略字段规范化 + 同策略去重 + 按角色查询。
//!
//! Python 版把 `v0`（角色 id）统一折成字符串形态，`v2`（方法）统一大写；
//! 这里在 `before_write` 里做同样的事，新增前再查一遍"同角色 + 同路径 + 同方法"。

use super::Permission;
use crate::common::as_role_id_str;
use crate::common::Patch;
use crate::common::{self, CrudService};
use crate::common::{BizError, BizResult};
use rsbatis::{select, Engine, Session};
use serde_json::{json, Value};

pub struct PermissionService<'a> {
    pub db: &'a mut Session<Engine>,
}

impl<'a> PermissionService<'a> {
    pub fn new(db: &'a mut Session<Engine>) -> Self {
        Self { db }
    }

    pub fn by_role(&mut self, role_id: i64) -> BizResult<Vec<Permission>> {
        self.db
            .all::<Permission>(
                &select::<Permission>()
                    .and_filter(Permission::v0().eq(as_role_id_str(&role_id.to_string())))
                    .and_filter(Permission::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)
    }
}

/// 取补丁里的字符串，缺省给默认值（`before_write` 与去重检查共用）。
fn patch_str(patch: &Patch, key: &str, default: &str) -> String {
    patch
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or(default)
        .to_string()
}

fn policy_exists(
    db: &mut Session<Engine>,
    ptype: &str,
    v0: &str,
    v1: &str,
    v2: &str,
) -> BizResult<bool> {
    let rows = db
        .fetch(
            select::<Permission>()
                .and_filter(Permission::ptype().eq(ptype.to_string()))
                .and_filter(Permission::v0().eq(v0.to_string()))
                .and_filter(Permission::v1().eq(v1.to_string()))
                .and_filter(Permission::v2().eq(v2.to_string()))
                .and_filter(Permission::deleted_at().is_null()),
        )
        .map_err(BizError::from_db)?;
    Ok(!rows.is_empty())
}

impl CrudService for Permission {
    fn before_write(_db: &mut Session<Engine>, patch: &mut Patch) -> BizResult<()> {
        if patch.get("ptype").map(Value::is_null).unwrap_or(true) {
            patch.insert("ptype".to_string(), json!("p"));
        }
        for key in ["v3", "v4", "v5"] {
            if patch.get(key).map(Value::is_null).unwrap_or(true) {
                patch.insert(key.to_string(), json!(""));
            }
        }
        if let Some(v0) = patch.get("v0").and_then(|v| v.as_str()) {
            patch.insert("v0".to_string(), json!(as_role_id_str(v0)));
        }
        if let Some(v2) = patch.get("v2").and_then(|v| v.as_str()) {
            if !v2.is_empty() {
                patch.insert("v2".to_string(), json!(v2.to_uppercase()));
            }
        }
        Ok(())
    }

    fn create_from_patch(db: &mut Session<Engine>, mut patch: Patch) -> BizResult<Self> {
        // 先规范字段，再做"同策略"预检，最后才落库
        Self::before_write(db, &mut patch)?;
        let ptype = patch_str(&patch, "ptype", "p");
        let v0 = patch_str(&patch, "v0", "");
        let v1 = patch_str(&patch, "v1", "");
        let v2 = patch_str(&patch, "v2", "").to_uppercase();
        if policy_exists(db, &ptype, &v0, &v1, &v2)? {
            return Err(BizError::conflict("同一角色的相同路径+方法策略已存在"));
        }
        common::create_from_patch::<Self>(db, patch)
    }
}
