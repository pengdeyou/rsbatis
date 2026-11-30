//! `CrudService`：通用 CRUD 协议 + 默认实现。
//!
//! 对应 Python 版 `common/base_service.py`。差别在写法：
//!
//! - Python 用 `**kwargs.exclude_unset` 拼 dict，这里把 DTO 序列化成 `Patch`（JSON 对象）；
//! - Python 用 `next_id()` 自己填主键，这里靠 rsbatis 的 snowflake 在 `insert` 时生成；
//! - Python 的 `beforeWrite` 是实例方法，这里是 `CrudService` 的关联函数：
//!   每个模块 `service.rs` 里 `impl CrudService for X {}` 就得到全部默认能力，
//!   要改哪一步（校验、级联、删除保护）就只覆盖那一个方法，和 Python 重写
//!   `save/delete` 是同一个思路。

use crate::common::{value_to_string, Model, Patch};
use crate::common::{BatchFailure, BatchRemove, ListQuery, PageData};
use crate::common::{BizError, BizResult};
use chrono::Local;
use rsbatis::{
    delete as delete_stmt, select, update as update_stmt, Engine, Expr, Order, PageRequest,
    SelectStmt, Session, Value,
};
use serde::Serialize;
use serde_json::Value as Json;

/// 一个模块的 Service 契约：默认实现即全套 CRUD，模块按需覆盖。
///
/// 覆盖示例（`service.rs`）：
/// ```ignore
/// impl CrudService for Dept {
///     fn delete(db: &mut Session<Engine>, e: &Self) -> BizResult<()> {
///         // 有子部门就拒绝
///         crate::common::default_delete::<Self>(db, e)
///     }
/// }
/// ```
pub trait CrudService: Model {
    fn list(db: &mut Session<Engine>, q: &ListQuery) -> BizResult<Vec<Self>> {
        crate::common::list::<Self>(db, q)
    }

    fn page(db: &mut Session<Engine>, q: &ListQuery) -> BizResult<PageData<Self>> {
        crate::common::page::<Self>(db, q)
    }

    fn get(db: &mut Session<Engine>, id: i64) -> BizResult<Self> {
        crate::common::get::<Self>(db, id)
    }

    fn create<D: Serialize>(db: &mut Session<Engine>, dto: &D) -> BizResult<Self> {
        crate::common::create::<Self, D>(db, dto)
    }

    fn create_from_patch(db: &mut Session<Engine>, patch: Patch) -> BizResult<Self> {
        crate::common::create_from_patch::<Self>(db, patch)
    }

    fn update<D: Serialize>(db: &mut Session<Engine>, id: i64, dto: &D) -> BizResult<Self> {
        crate::common::update::<Self, D>(db, id, dto)
    }

    fn update_from_patch(db: &mut Session<Engine>, id: i64, patch: Patch) -> BizResult<Self> {
        crate::common::update_from_patch::<Self>(db, id, patch)
    }

    fn remove(db: &mut Session<Engine>, id: i64) -> BizResult<()> {
        crate::common::remove::<Self>(db, id)
    }

    fn set_status(db: &mut Session<Engine>, id: i64, value: i32) -> BizResult<Self> {
        crate::common::set_status::<Self>(db, id, value)
    }

    fn batch_create(db: &mut Session<Engine>, items: Vec<Json>) -> (Vec<Self>, Vec<BatchFailure>) {
        crate::common::batch_create::<Self>(db, items)
    }

    fn batch_remove(db: &mut Session<Engine>, ids: Vec<i64>) -> BizResult<BatchRemove> {
        crate::common::batch_remove::<Self>(db, ids)
    }

    // ---------------- 写入钩子 ----------------

    /// 落库前补默认值（UUID、父节点默认值等）。
    fn before_create(_db: &mut Session<Engine>, _patch: &mut Patch) -> BizResult<()> {
        Ok(())
    }

    /// 新增与更新都会走：密码加密、字段规范化。
    fn before_write(_db: &mut Session<Engine>, _patch: &mut Patch) -> BizResult<()> {
        Ok(())
    }

    /// 新增完成后：写关联表、回填派生字段。
    fn after_create(_db: &mut Session<Engine>, _entity: &mut Self) -> BizResult<()> {
        Ok(())
    }

    /// 删除前校验：有子节点 / 有引用时拒绝。
    fn before_delete(_db: &mut Session<Engine>, _entity: &Self) -> BizResult<()> {
        Ok(())
    }

    /// 默认删除：有软删除列就走软删除，否则物理删除。
    fn delete(db: &mut Session<Engine>, entity: &Self) -> BizResult<()> {
        default_delete::<Self>(db, entity)
    }
}

/// 默认删除实现；模块想改成"级联"或"归档"时覆盖 `CrudService::delete`。
pub fn default_delete<E: Model>(db: &mut Session<Engine>, entity: &E) -> BizResult<()> {
    if E::HAS_IS_DELETED || E::HAS_DELETED_AT {
        let now = Local::now().naive_local();
        let mut stmt = update_stmt::<E>();
        if E::HAS_IS_DELETED {
            stmt = stmt.set_raw("is_deleted", Value::I32(1));
        }
        if E::HAS_DELETED_AT {
            stmt = stmt.set_raw("deleted_at", Value::DateTime(now));
        }
        db.execute(stmt.and_filter(E::id_eq(entity.id())))
            .map_err(BizError::from_db)?;
    } else {
        db.execute(delete_stmt::<E>().and_filter(E::id_eq(entity.id())))
            .map_err(BizError::from_db)?;
    }
    Ok(())
}

/// 多个条件合成一个 AND；空列表返回 `None`，避免生成 `WHERE ()`。
pub fn combine(mut conds: Vec<Expr>) -> Option<Expr> {
    match conds.len() {
        0 => None,
        1 => conds.pop(),
        _ => Some(Expr::and(conds)),
    }
}

/// 未删除条件（可能为空）。
pub fn active_expr<E: Model>() -> Option<Expr> {
    combine(E::active())
}

/// 由查询参数构造 SELECT：软删除过滤 + 任意列等值过滤 + 关键字 + 排序。
pub fn build_stmt<E: Model>(q: &ListQuery) -> BizResult<SelectStmt> {
    let mut conds = E::active();

    for (key, raw) in &q.filters {
        match E::filter_expr(key, raw) {
            Some(Ok(expr)) => conds.push(expr),
            Some(Err(e)) => return Err(e),
            None => {
                return Err(BizError::bad_request(format!(
                    "{} 不支持的查询参数：{key}",
                    E::NAME
                )))
            }
        }
    }

    if let Some(keyword) = &q.keyword {
        let pattern = format!("%{keyword}%");
        let ors: Vec<Expr> = E::SEARCH
            .iter()
            .filter_map(|field| E::like_expr(field, &pattern))
            .collect();
        if !ors.is_empty() {
            conds.push(Expr::or(ors));
        }
    }

    let mut stmt = select::<E>();
    if let Some(filter) = combine(conds) {
        stmt = stmt.and_filter(filter);
    }

    stmt = match &q.sort_by {
        Some(name) => {
            let expr = E::sort_expr(name).ok_or_else(|| {
                BizError::bad_request(format!("{} 不支持按 `{name}` 排序", E::NAME))
            })?;
            let direction = if q.sort == "desc" {
                Order::Desc
            } else {
                Order::Asc
            };
            stmt.order_by(expr, direction)
        }
        None => {
            let mut stmt = stmt;
            for field in E::ORDER {
                if let Some(expr) = E::sort_expr(field) {
                    stmt = stmt.order_by(expr, Order::Asc);
                }
            }
            stmt
        }
    };

    Ok(stmt)
}

/// 全量列表（`GET /api/<module>`）。
pub fn list<E: Model>(db: &mut Session<Engine>, q: &ListQuery) -> BizResult<Vec<E>> {
    let stmt = build_stmt::<E>(q)?;
    db.all::<E>(&stmt).map_err(BizError::from_db)
}

/// 分页列表（`GET /api/<module>/page`）。
pub fn page<E: Model>(db: &mut Session<Engine>, q: &ListQuery) -> BizResult<PageData<E>> {
    let stmt = build_stmt::<E>(q)?;
    let page = db
        .paginate::<E>(&stmt, PageRequest::new(q.page_no, q.page_size))
        .map_err(BizError::from_db)?;

    Ok(PageData {
        total: page.total,
        page_no: q.page_no,
        page_size: q.page_size,
        items: page.items,
    })
}

/// 详情（`GET /api/<module>/{id}`）。软删除的行视为不存在。
pub fn get<E: Model>(db: &mut Session<Engine>, id: i64) -> BizResult<E> {
    let mut stmt = select::<E>().and_filter(E::id_eq(id));
    if let Some(active) = active_expr::<E>() {
        stmt = stmt.and_filter(active);
    }
    db.one::<E>(&stmt)
        .map_err(BizError::from_db)?
        .ok_or_else(|| BizError::not_found(format!("{} id={id} 不存在", E::NAME)))
}

/// 用补丁新增（批量接口也走这里）。返回新建的实体（主键已回填）。
pub fn create_from_patch<E: CrudService>(
    db: &mut Session<Engine>,
    mut patch: Patch,
) -> BizResult<E> {
    E::before_create(db, &mut patch)?;
    E::before_write(db, &mut patch)?;

    let mut entity = E::default();
    entity.apply(&patch)?;
    assert_unique::<E>(db, &patch, None)?;
    entity.touch_create(Local::now().naive_local());

    let id = db.insert(&entity).map_err(BizError::from_db)?;
    entity.set_id(id);

    E::after_create(db, &mut entity)?;
    Ok(entity)
}

/// 用 DTO 新增。
pub fn create<E: CrudService, D: Serialize>(db: &mut Session<Engine>, dto: &D) -> BizResult<E> {
    let patch = crate::common::patch_of(dto)?;
    // 走 trait 方法而不是自由函数：模块覆盖了 create_from_patch 时（账号文案、策略去重）才生效
    E::create_from_patch(db, patch)
}

/// 用补丁更新；只写补丁里出现的字段。
pub fn update_from_patch<E: CrudService>(
    db: &mut Session<Engine>,
    id: i64,
    mut patch: Patch,
) -> BizResult<E> {
    let mut entity = get::<E>(db, id)?;

    E::before_write(db, &mut patch)?;
    entity.apply(&patch)?;
    assert_unique::<E>(db, &patch, Some(id))?;
    entity.touch_update(Local::now().naive_local());

    db.save(&entity).map_err(BizError::from_db)?;
    Ok(entity)
}

/// 用 DTO 更新。
pub fn update<E: CrudService, D: Serialize>(
    db: &mut Session<Engine>,
    id: i64,
    dto: &D,
) -> BizResult<E> {
    let patch = crate::common::patch_of(dto)?;
    // 同上：Role/Dept 覆盖了 update_from_patch（父节点标记、祖先链级联）
    E::update_from_patch(db, id, patch)
}

/// 删除单条：先跑 `before_delete` 校验，再按模块的删除策略执行。
pub fn remove<E: CrudService>(db: &mut Session<Engine>, id: i64) -> BizResult<()> {
    let entity = get::<E>(db, id)?;
    E::before_delete(db, &entity)?;
    E::delete(db, &entity)
}

/// 唯一性预检：命中已有行（排除自身）就返回 409。
pub fn assert_unique<E: Model>(
    db: &mut Session<Engine>,
    patch: &Patch,
    exclude_id: Option<i64>,
) -> BizResult<()> {
    for field in E::UNIQUE {
        let Some(value) = patch.get(*field) else {
            continue;
        };
        if value.is_null() {
            continue;
        }
        let raw = value_to_string(value);
        let Some(candidate) = E::filter_expr(field, &raw) else {
            continue;
        };
        let expr = candidate?;

        let mut stmt = select::<E>().and_filter(expr);
        if let Some(id) = exclude_id {
            stmt = stmt.and_filter(E::id_ne(id));
        }
        if let Some(active) = active_expr::<E>() {
            stmt = stmt.and_filter(active);
        }
        if !db.fetch(&stmt).map_err(BizError::from_db)?.is_empty() {
            return Err(BizError::conflict(format!("{field}={raw} 已存在")));
        }
    }
    Ok(())
}

/// 状态切换（`PUT /api/<module>/{id}/status`），返回更新后的实体。
pub fn set_status<E: Model>(db: &mut Session<Engine>, id: i64, value: i32) -> BizResult<E> {
    let Some(column) = E::STATUS_COL else {
        return Err(BizError::bad_request(format!("{} 不支持状态切换", E::NAME)));
    };
    if !(0..=1).contains(&value) {
        return Err(BizError::validation(format!(
            "状态值只能是 0 或 1，收到 {value}"
        )));
    }

    // 先确认行存在且未删除，再落库（与单条更新同语义）
    get::<E>(db, id)?;
    db.execute(
        update_stmt::<E>()
            .set_raw(column, Value::I32(value))
            .and_filter(E::id_eq(id)),
    )
    .map_err(BizError::from_db)?;
    get::<E>(db, id)
}

/// 批量新增：逐条独立，失败不影响其他条。
pub fn batch_create<E: CrudService>(
    db: &mut Session<Engine>,
    items: Vec<Json>,
) -> (Vec<E>, Vec<BatchFailure>) {
    let mut created = Vec::new();
    let mut failed = Vec::new();

    for (index, item) in items.into_iter().enumerate() {
        match item {
            Json::Object(patch) => match E::create_from_patch(db, patch) {
                Ok(entity) => created.push(entity),
                Err(e) => failed.push(BatchFailure {
                    index,
                    code: e.code,
                    msg: e.msg,
                }),
            },
            _ => failed.push(BatchFailure {
                index,
                code: 422,
                msg: "items 里每一项都必须是 JSON 对象".to_string(),
            }),
        }
    }
    (created, failed)
}

/// 批量删除：不存在的 id 记入 `notFound`，其余错误（例如有子节点不能删）中断整批。
pub fn batch_remove<E: CrudService>(
    db: &mut Session<Engine>,
    ids: Vec<i64>,
) -> BizResult<BatchRemove> {
    let mut success = 0usize;
    let mut not_found = Vec::new();

    for id in ids {
        match remove::<E>(db, id) {
            Ok(()) => success += 1,
            Err(e) if e.code == 404 => not_found.push(id),
            Err(e) => return Err(e),
        }
    }
    Ok(BatchRemove { success, not_found })
}
