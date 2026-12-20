//! MyBatis-Plus 风格 Wrapper 的行为测试（Rust 侧）。
//!
//! 规范见 gbatis 仓库的 `WRAPPER.md`（家族共用同一份 ✓）。

use rsbatis_core::{render_expr, Value};
use rsbatis_orm::{QueryWrapper, UpdateWrapper};

/// 把条件渲染成 SQL 片段（用 SQLite 方言 ✓）。
fn render(exprs: &[rsbatis_core::Expr]) -> String {
    let dialect = rsbatis_core::Dialect::Sqlite;
    let mut sql = String::new();
    let mut params = Vec::new();
    let mut warnings = Vec::new();
    for (i, e) in exprs.iter().enumerate() {
        if i > 0 {
            sql.push_str(" AND ");
        }
        render_expr(e, dialect, &mut sql, &mut params, &mut warnings, 0);
    }
    sql
}

#[test]
fn comparison_conditions() {
    let w = QueryWrapper::new()
        .eq("status", 1i64)
        .ne("kind", 2i64)
        .gt("age", 18i64)
        .ge("score", 60i64)
        .lt("age", 60i64)
        .le("level", 3i64);
    let sql = render(&w.exprs());
    assert!(sql.contains("\"status\" = ?"), "{}", sql);
    assert!(sql.contains("\"kind\" <> ?"), "{}", sql);
    assert!(sql.contains("\"age\" > ?"), "{}", sql);
    assert!(sql.contains("\"score\" >= ?"), "{}", sql);
    assert!(sql.contains("\"level\" <= ?"), "{}", sql);
}

#[test]
fn like_variants() {
    let w = QueryWrapper::new()
        .like("name", "张%")
        .like_left("email", "a")
        .like_right("code", "Z")
        .not_like("x", "y");
    let sql = render(&w.exprs());
    assert_eq!(sql.matches("LIKE").count(), 4, "{}", sql);
    assert!(sql.contains("NOT LIKE"), "{}", sql);
}

#[test]
fn in_and_between() {
    let w = QueryWrapper::new()
        .in_list("id", vec![Value::I64(1), Value::I64(2)])
        .not_in_list("kind", vec![Value::I64(9)])
        .between("created", Value::I64(1), Value::I64(9));
    let sql = render(&w.exprs());
    assert!(sql.contains("IN"), "{}", sql);
    assert!(sql.contains("NOT IN"), "{}", sql);
    assert!(sql.contains("BETWEEN"), "{}", sql);
}

#[test]
fn null_conditions() {
    let w = QueryWrapper::new()
        .is_null("deleted_at")
        .is_not_null("updated_at");
    let sql = render(&w.exprs());
    assert!(sql.contains("IS NULL"), "{}", sql);
    assert!(sql.contains("IS NOT NULL"), "{}", sql);
}

#[test]
fn or_group_semantics() {
    let w = QueryWrapper::new().eq("status", 1i64).or(vec![
        rsbatis_core::Expr::cmp(
            rsbatis_core::BinOp::Eq,
            rsbatis_core::Expr::bare_col("name"),
            rsbatis_core::Expr::Val(Value::Text("张三".into())),
        ),
        rsbatis_core::Expr::cmp(
            rsbatis_core::BinOp::Eq,
            rsbatis_core::Expr::bare_col("name"),
            rsbatis_core::Expr::Val(Value::Text("李四".into())),
        ),
    ]);
    let sql = render(&w.exprs());
    assert!(sql.contains("OR"), "{}", sql);
    // 两个条件之间只有 1 个 OR ✓
    assert_eq!(sql.matches(" OR ").count(), 1, "{}", sql);
}

#[test]
fn projection_and_ordering() {
    let w = QueryWrapper::new()
        .select(&["id", "name"])
        .group_by(&["dept"])
        .order_by_asc(&["created_at"])
        .order_by_desc(&["id"]);
    assert_eq!(w.selects(), ["id", "name"]);
    assert_eq!(w.group_by_columns(), ["dept"]);
    assert_eq!(w.order_by(), ["created_at", "id"]);
    assert!(w.is_desc());
}

#[test]
fn empty_wrapper() {
    let w = QueryWrapper::new();
    assert!(w.is_empty());
    let w = w.eq("a", 1i64);
    assert!(!w.is_empty());
}

#[test]
fn update_wrapper_sets() {
    let mut w = UpdateWrapper::new()
        .set("status", 2i64)
        .set_if_present("remark", None)
        .set_if_present("tag", Some(Value::Text("x".into())))
        .incr("score", 1)
        .decr("stock", 2);
    assert!(w.has_set());
    assert_eq!(w.sets().len(), 2, "null 不该被设置 ✓");
    assert_eq!(w.set_sql_map().len(), 2);
    assert_eq!(w.set_sql_map()[0].1, "score + 1");
    assert_eq!(w.set_sql_map()[1].1, "stock - 2");
    // 条件部分与查询构造器同一套 ✓
    w = w.eq("id", 7i64);
    let sql = render(&w.exprs());
    assert!(sql.contains("\"id\" = ?"), "{}", sql);
}
