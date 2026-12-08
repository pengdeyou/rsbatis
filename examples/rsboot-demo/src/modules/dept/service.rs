//! `Dept` 服务：部门树、祖先链维护（`ancestors`）、移动级联、删除保护。
//!
//! `ancestors` 是冗余字段（形如 `"0,1,5"`）。新增、改父节点、移动时都要重算，
//! 并且把整棵子树的路径前缀一起替换，否则按祖先链过滤的地方会拿到过期数据。

use super::Dept;
use crate::common::build_tree;
use crate::common::{self, CrudService};
use crate::common::{BizError, BizResult};
use crate::common::{Model, Patch};
use crate::modules::user_dept::UserDept;
use rsbatis::{select, Engine, Session};
use serde_json::{json, Value};

pub struct DeptService<'a> {
    pub db: &'a mut Session<Engine>,
}

impl<'a> DeptService<'a> {
    pub fn new(db: &'a mut Session<Engine>) -> Self {
        Self { db }
    }

    /// 父部门的祖先链 + 父 id；父为根时返回 `"0"`。
    pub fn ancestors_of(&mut self, parent_id: i64) -> BizResult<String> {
        if parent_id == 0 {
            return Ok("0".to_string());
        }
        let parent = Dept::get(self.db, parent_id)?;
        let base = parent.ancestors.trim_matches(',').to_string();
        Ok(if base.is_empty() {
            format!("0,{}", parent.id)
        } else {
            format!("{base},{}", parent.id)
        })
    }

    pub fn tree(&mut self) -> BizResult<Vec<Value>> {
        let mut rows = self
            .db
            .all::<Dept>(
                &select::<Dept>()
                    .and_filter(Dept::is_deleted().eq(0i64))
                    .and_filter(Dept::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)?;
        rows.sort_by_key(|d| (d.sort, d.id));
        Ok(build_tree(rows.iter().map(dept_node).collect()))
    }

    pub fn children(&mut self, parent_id: i64) -> BizResult<Vec<Dept>> {
        self.db
            .all::<Dept>(
                &select::<Dept>()
                    .and_filter(Dept::parent_id().eq(parent_id))
                    .and_filter(Dept::is_deleted().eq(0i64))
                    .and_filter(Dept::deleted_at().is_null()),
            )
            .map_err(BizError::from_db)
    }

    /// 移动部门：不能挂到自身或自己的子孙下；移动后级联刷新子孙 `ancestors`。
    pub fn move_to(&mut self, dept_id: i64, new_parent_id: i64) -> BizResult<Dept> {
        let mut dept = Dept::get(self.db, dept_id)?;
        if new_parent_id != 0 {
            let parent = Dept::get(self.db, new_parent_id)?;
            let is_descendant = parent.id == dept.id
                || parent
                    .ancestors
                    .split(',')
                    .any(|segment| segment.trim() == dept.id.to_string());
            if is_descendant {
                return Err(BizError::conflict("不能把部门移动到它自己的子孙节点下"));
            }
        }

        let new_ancestors = self.ancestors_of(new_parent_id)?;
        let old_prefix = full_path(&dept);
        dept.parent_id = new_parent_id;
        dept.ancestors = new_ancestors;
        let new_prefix = full_path(&dept);

        self.db.save(&dept).map_err(BizError::from_db)?;
        cascade_descendants(self.db, dept.id, &old_prefix, &new_prefix)?;
        Ok(dept)
    }
}

fn full_path(dept: &Dept) -> String {
    if dept.ancestors.is_empty() {
        format!("0,{}", dept.id)
    } else {
        format!("{},{}", dept.ancestors, dept.id)
    }
}

fn dept_node(d: &Dept) -> Value {
    json!({
        "id": d.id,
        "parent_id": d.parent_id,
        "ancestors": d.ancestors,
        "dept_name": d.dept_name,
        "full_name": d.full_name,
        "dept_code": d.dept_code,
        "sort": d.sort,
        "status": d.status,
    })
}

/// 把子孙路径里以 `old_prefix` 开头的 `ancestors` 换成 `new_prefix`。
fn cascade_descendants(
    db: &mut Session<Engine>,
    self_id: i64,
    old_prefix: &str,
    new_prefix: &str,
) -> BizResult<()> {
    let rows = db
        .all::<Dept>(
            &select::<Dept>()
                .and_filter(Dept::ancestors().like(format!("%{old_prefix}%")))
                .and_filter(Dept::id_ne(self_id)),
        )
        .map_err(BizError::from_db)?;

    for mut row in rows {
        if row.ancestors.starts_with(old_prefix) {
            row.ancestors = format!("{new_prefix}{}", &row.ancestors[old_prefix.len()..]);
            db.save(&row).map_err(BizError::from_db)?;
        }
    }
    Ok(())
}

impl CrudService for Dept {
    /// 新增时按父节点算出祖先链，回填进补丁（这样插入前就能校验父节点存在）。
    fn before_create(db: &mut Session<Engine>, patch: &mut Patch) -> BizResult<()> {
        let parent_id = patch.get("parent_id").and_then(|v| v.as_i64()).unwrap_or(0);
        if patch.get("parent_id").map(Value::is_null).unwrap_or(true) {
            patch.insert("parent_id".to_string(), json!(0));
        }
        let mut svc = DeptService::new(db);
        let ancestors = svc.ancestors_of(parent_id)?;
        patch.insert("ancestors".to_string(), json!(ancestors));
        Ok(())
    }

    /// 更新时若换了父节点，重算祖先链并级联刷新子孙。
    fn update_from_patch(db: &mut Session<Engine>, id: i64, mut patch: Patch) -> BizResult<Self> {
        let old = Dept::get(db, id)?;
        let old_prefix = full_path(&old);

        if patch.get("parent_id").map(Value::is_null).unwrap_or(false) {
            patch.insert("parent_id".to_string(), json!(0));
        }
        if let Some(parent_id) = patch.get("parent_id").and_then(|v| v.as_i64()) {
            if parent_id != old.parent_id {
                let mut svc = DeptService::new(db);
                let ancestors = svc.ancestors_of(parent_id)?;
                patch.insert("ancestors".to_string(), json!(ancestors));
            }
        }

        let dept = common::update_from_patch::<Self>(db, id, patch)?;
        let new_prefix = full_path(&dept);
        if old_prefix != new_prefix {
            cascade_descendants(db, dept.id, &old_prefix, &new_prefix)?;
        }
        Ok(dept)
    }

    fn delete(db: &mut Session<Engine>, entity: &Self) -> BizResult<()> {
        let has_child = !db
            .fetch(
                select::<Dept>()
                    .and_filter(Dept::parent_id().eq(entity.id))
                    .and_filter(Dept::is_deleted().eq(0i64)),
            )
            .map_err(BizError::from_db)?
            .is_empty();
        if has_child {
            return Err(BizError::conflict("该部门下还有子部门，请先删除子部门"));
        }

        let used = !db
            .fetch(select::<UserDept>().and_filter(UserDept::dept_id().eq(entity.id)))
            .map_err(BizError::from_db)?
            .is_empty();
        if used {
            return Err(BizError::conflict("该部门仍有用户归属，无法删除"));
        }

        common::default_delete::<Self>(db, entity)
    }
}
