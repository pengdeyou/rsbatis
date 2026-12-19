//! 跨语言 SQL 语料对照 · ORM 对照层。
//!
//! 语料定义「这条 SQL 应该得到什么结果」；这里用 rsbatis 自己的 **ORM / 表达式 API**
//! 表达同一条查询，断言结果与语料里的期望完全一致（复用同一份 expect，
//! 不重复写期望值）。
//!
//! 与 Python 侧的 ORM 对照层对齐（pbatis/test/sql_corpus/test_sql_corpus_orm.py）。

use std::fs;
use std::path::PathBuf;

use rsbatis::{Dialect, Entity, FromRow, Session, SqliteDriver, Value};
use serde_json::Value as Json;

// ---------- 语料实体（与语料 schema 一一对应） ----------

#[derive(Entity, FromRow)]
#[rsbatis(table = "t_dept")]
struct CorpusDept {
    id: i64,
    name: String,
    region: Option<String>,
}

#[derive(Entity, FromRow)]
#[rsbatis(table = "t_user")]
struct CorpusUser {
    id: i64,
    name: String,
    email: Option<String>,
    age: Option<i32>,
    dept_id: Option<i64>,
}

#[derive(Entity, FromRow)]
#[rsbatis(table = "t_order")]
struct CorpusOrder {
    id: i64,
    user_id: i64,
    amount: Option<f64>,
    status: String,
    remark: Option<String>,
}

// ---------- 语料加载 ----------

fn corpus_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../sql_corpus/corpus.json")
}

fn load_corpus() -> Json {
    let path = corpus_path();
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("读取语料失败 {}: {}", path.display(), e));
    serde_json::from_str(&text).expect("解析语料失败")
}

/// 语料条目（按 id 找）。
fn statement(corpus: &Json, id: &str) -> Json {
    corpus
        .get("statements")
        .and_then(Json::as_array)
        .and_then(|items| {
            items
                .iter()
                .find(|s| s.get("id").and_then(Json::as_str) == Some(id))
                .cloned()
        })
        .unwrap_or_else(|| panic!("找不到语料语句：{}", id))
}

/// 建会话并灌好语料的表结构与种子数据。
fn new_session(corpus: &Json) -> Session<SqliteDriver> {
    let mut db = Session::new(SqliteDriver::open_in_memory().expect("打开 SQLite 失败"));
    db.driver_mut()
        .execute_batch("PRAGMA foreign_keys = OFF;")
        .expect("关闭外键强制失败");
    let mut script = String::new();
    if let Some(items) = corpus.get("schema").and_then(Json::as_array) {
        for item in items {
            if let Some(text) = item.as_str() {
                script.push_str(text);
                script.push(';');
            }
        }
    }
    if let Some(items) = corpus.get("seeds").and_then(Json::as_array) {
        for item in items {
            if let Some(text) = item.get("sql").and_then(Json::as_str) {
                script.push_str(text);
                script.push(';');
            }
        }
    }
    db.driver_mut()
        .execute_batch(&script)
        .expect("建表与种子数据失败");
    db
}

// ---------- 断言辅助 ----------

/// 值相等（数值带浮点容差，其余按文本比较）。
fn value_equals(actual: &Value, expected: &Json) -> bool {
    if actual.is_null() {
        return expected.is_null();
    }
    if expected.is_null() {
        return false;
    }
    match (actual, expected) {
        (Value::Bool(a), Json::Bool(b)) => a == b,
        (Value::Text(a), Json::String(b)) => a == b,
        (Value::I64(a), Json::Number(b)) => {
            let e = b.as_f64().unwrap_or(f64::NAN);
            ((*a as f64) - e).abs() <= f64::max(1e-9, e.abs() * 1e-9)
        }
        (Value::F64(a), Json::Number(b)) => {
            let e = b.as_f64().unwrap_or(f64::NAN);
            (a - e).abs() <= f64::max(1e-9, e.abs() * 1e-9)
        }
        (a, b) => a.to_string() == b.as_str().unwrap_or_default(),
    }
}

/// 语料里的期望行。
fn expected_rows(spec: &Json) -> Vec<Vec<Json>> {
    spec.get("expect")
        .and_then(|e| e.get("rows"))
        .and_then(Json::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| row.as_array().cloned().unwrap_or_default())
                .collect()
        })
        .unwrap_or_default()
}

/// 断言结果集与语料期望一致。
fn assert_rows(id: &str, actual: &[Vec<Value>], spec: &Json) {
    let expected = expected_rows(spec);
    assert_eq!(
        expected.len(),
        actual.len(),
        "{}：行数不符（期望 {:?}）",
        id,
        expected
    );
    for (i, want_row) in expected.iter().enumerate() {
        assert_eq!(
            want_row.len(),
            actual[i].len(),
            "{}：第 {} 行列数不符",
            id,
            i
        );
        for (c, want) in want_row.iter().enumerate() {
            assert!(
                value_equals(&actual[i][c], want),
                "{}：第 {} 行第 {} 列不符，期望 {} 实际 {}",
                id,
                i,
                c,
                want,
                actual[i][c]
            );
        }
    }
}

/// 执行查询并按位置取行（投影列不全时实体映射会报 ColumnNotFound）。
fn fetch_rows(db: &mut Session<SqliteDriver>, stmt: &rsbatis::Sql, err: &str) -> Vec<Vec<Value>> {
    let rows = db
        .fetch(stmt.clone())
        .unwrap_or_else(|e| panic!("{}: {}", err, e));
    rows.iter().map(|r| r.values().to_vec()).collect()
}

// ---------- 用例 ----------

#[test]
fn sql_corpus_orm_matches_python() {
    let corpus = load_corpus();
    let mut db = new_session(&corpus);

    // 投影 + 排序
    let stmt = rsbatis::select::<CorpusUser>()
        .columns(["id", "name"])
        .order_by(rsbatis::Expr::Col("t_user", "id"), rsbatis_core::Order::Asc)
        .build(Dialect::Sqlite);
    let rows = fetch_rows(&mut db, &stmt, "投影查询失败");
    assert_rows(
        "select_projection",
        &rows,
        &statement(&corpus, "select_projection"),
    );

    // 比较运算：> 与 BETWEEN
    let stmt = rsbatis::select::<CorpusUser>()
        .columns(["id"])
        .filter(CorpusUser::age().gt(35))
        .order_by(rsbatis::Expr::Col("t_user", "id"), rsbatis_core::Order::Asc)
        .build(Dialect::Sqlite);
    let rows = fetch_rows(&mut db, &stmt, "> 查询失败");
    assert_rows(
        "select_where_gt",
        &rows,
        &statement(&corpus, "select_where_gt"),
    );

    let stmt = rsbatis::select::<CorpusUser>()
        .columns(["id"])
        .filter(CorpusUser::age().between(25, 35))
        .order_by(rsbatis::Expr::Col("t_user", "id"), rsbatis_core::Order::Asc)
        .build(Dialect::Sqlite);
    let rows = fetch_rows(&mut db, &stmt, "BETWEEN 查询失败");
    assert_rows(
        "select_where_between",
        &rows,
        &statement(&corpus, "select_where_between"),
    );

    // IN 与 IS NULL
    let stmt = rsbatis::select::<CorpusUser>()
        .columns(["id"])
        .filter(CorpusUser::id().in_([1i64, 3, 5]))
        .order_by(rsbatis::Expr::Col("t_user", "id"), rsbatis_core::Order::Asc)
        .build(Dialect::Sqlite);
    let rows = fetch_rows(&mut db, &stmt, "IN 查询失败");
    assert_rows(
        "select_where_in_literal",
        &rows,
        &statement(&corpus, "select_where_in_literal"),
    );

    let stmt = rsbatis::select::<CorpusUser>()
        .columns(["id"])
        .filter(CorpusUser::email().is_null())
        .order_by(rsbatis::Expr::Col("t_user", "id"), rsbatis_core::Order::Asc)
        .build(Dialect::Sqlite);
    let rows = fetch_rows(&mut db, &stmt, "IS NULL 查询失败");
    assert_rows(
        "select_where_is_null",
        &rows,
        &statement(&corpus, "select_where_is_null"),
    );

    // AND / OR 组合：dept_id = 1 OR (dept_id = 2 AND age > 30)
    let stmt = rsbatis::select::<CorpusUser>()
        .columns(["id"])
        .filter(rsbatis::Expr::or(vec![
            CorpusUser::dept_id().eq(1),
            rsbatis::Expr::and(vec![CorpusUser::dept_id().eq(2), CorpusUser::age().gt(30)]),
        ]))
        .order_by(rsbatis::Expr::Col("t_user", "id"), rsbatis_core::Order::Asc)
        .build(Dialect::Sqlite);
    let rows = fetch_rows(&mut db, &stmt, "AND/OR 查询失败");
    assert_rows(
        "select_where_precedence",
        &rows,
        &statement(&corpus, "select_where_precedence"),
    );

    // DISTINCT 与分页
    let stmt = rsbatis::select::<CorpusUser>()
        .columns(["dept_id"])
        .distinct()
        .order_by(
            rsbatis::Expr::Col("t_user", "dept_id"),
            rsbatis_core::Order::Asc,
        )
        .build(Dialect::Sqlite);
    let rows = fetch_rows(&mut db, &stmt, "DISTINCT 查询失败");
    assert_rows(
        "select_distinct",
        &rows,
        &statement(&corpus, "select_distinct"),
    );

    let stmt = rsbatis::select::<CorpusUser>()
        .columns(["id"])
        .order_by(rsbatis::Expr::Col("t_user", "id"), rsbatis_core::Order::Asc)
        .limit(2)
        .offset(2)
        .build(Dialect::Sqlite);
    let rows = fetch_rows(&mut db, &stmt, "分页查询失败");
    assert_rows(
        "select_limit_offset",
        &rows,
        &statement(&corpus, "select_limit_offset"),
    );

    // 内连接
    let stmt = rsbatis::select::<CorpusUser>()
        .columns(["id", "name"])
        .column_expr(rsbatis::Expr::Col("t_order", "id"))
        .join::<CorpusOrder>(
            rsbatis_core::JoinKind::Inner,
            CorpusOrder::user_id().eq_col(CorpusUser::id()),
        )
        .filter(CorpusUser::id().eq(1))
        .order_by(
            rsbatis::Expr::Col("t_order", "id"),
            rsbatis_core::Order::Asc,
        )
        .build(Dialect::Sqlite);
    let rows = fetch_rows(&mut db, &stmt, "JOIN 查询失败");
    assert_rows("join_inner", &rows, &statement(&corpus, "join_inner"));

    // IN 子查询
    let sub = rsbatis::select::<CorpusDept>()
        .columns(["id"])
        .filter(CorpusDept::region().eq("华南"));
    let stmt = rsbatis::select::<CorpusUser>()
        .columns(["id"])
        .filter(CorpusUser::dept_id().in_subquery(&sub))
        .order_by(rsbatis::Expr::Col("t_user", "id"), rsbatis_core::Order::Asc)
        .build(Dialect::Sqlite);
    let rows = fetch_rows(&mut db, &stmt, "子查询失败");
    assert_rows("subquery_in", &rows, &statement(&corpus, "subquery_in"));

    // 全字段查询走实体映射（FromRow）
    let stmt = rsbatis::select::<CorpusUser>()
        .order_by(rsbatis::Expr::Col("t_user", "id"), rsbatis::Order::Asc)
        .build(Dialect::Sqlite);
    let users: Vec<CorpusUser> = db.all(&stmt).expect("实体映射查询失败");
    let rows: Vec<Vec<Value>> = users
        .iter()
        .map(|u| vec![Value::I64(u.id), Value::Text(u.name.clone())])
        .collect();
    assert_rows(
        "select_projection",
        &rows,
        &statement(&corpus, "select_projection"),
    );

    println!("corpus cases: 11");

    // 条件更新与删除
    let affected = db
        .execute(
            rsbatis::update::<CorpusUser>()
                .set(CorpusUser::age(), 99)
                .filter(CorpusUser::id().eq(1))
                .build(Dialect::Sqlite),
        )
        .expect("更新失败");
    assert_eq!(
        affected,
        statement(&corpus, "dml_update_where")
            .get("expect")
            .and_then(|e| e.get("rowcount"))
            .and_then(Json::as_u64)
            .unwrap_or_default() as usize,
        "dml_update_where：受影响行数不符"
    );

    let affected = db
        .execute(
            rsbatis::delete::<CorpusOrder>()
                .filter(CorpusOrder::status().eq("CANCEL"))
                .build(Dialect::Sqlite),
        )
        .expect("删除失败");
    assert_eq!(
        affected,
        statement(&corpus, "dml_delete_where")
            .get("expect")
            .and_then(|e| e.get("rowcount"))
            .and_then(Json::as_u64)
            .unwrap_or_default() as usize,
        "dml_delete_where：受影响行数不符"
    );
}
