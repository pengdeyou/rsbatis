//! 跨语言 SQL 语料对照 · 执行层（SQLite 真跑）。
//!
//! 语料本体是 `sql_corpus/corpus.json`（语言无关），与 PyBatis / jBatis / pbatis /
//! gbatis 侧是同一份内容。这里每条可执行语句在独立的内存 SQLite 库上真实跑通，
//! 按语料声明断言行数 / 行内容 / 标量值 —— 形成
//! 「同一条 SQL 在五个语言上结果一致」的强约束。
//!
//! 方言专属语句（MySQL / PostgreSQL / Oracle / SQL Server）不在这里执行：
//! 与其它语言一致，由各自语言的编译层覆盖。

use std::fs;
use std::path::PathBuf;

use rsbatis::{Column, Dialect, Entity, Session, Sql, SqliteDriver, Value};
use serde_json::Value as Json;

/// 语料实体（表达式 API 构造 IN 列表时用）。
#[derive(Entity)]
#[rsbatis(table = "t_user")]
struct CorpusUser {
    id: i64,
    name: String,
    email: Option<String>,
    age: Option<i32>,
    dept_id: Option<i64>,
}

/// 语料文件路径（工作区根下的 sql_corpus/）。
fn corpus_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../sql_corpus/corpus.json")
}

/// 读取语料。
fn load_corpus() -> Json {
    let path = corpus_path();
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("读取语料失败 {}: {}", path.display(), e));
    serde_json::from_str(&text).expect("解析语料失败")
}

/// JSON 值 → rsbatis 值。
fn to_value(v: &Json) -> Value {
    match v {
        Json::Null => Value::Null,
        Json::Bool(b) => Value::Bool(*b),
        Json::Number(n) => {
            if let Some(i) = n.as_i64() {
                Value::I64(i)
            } else {
                Value::F64(n.as_f64().unwrap_or(0.0))
            }
        }
        Json::String(s) => Value::Text(s.clone()),
        other => Value::Text(other.to_string()),
    }
}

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
            (*a as f64 - e).abs() <= f64::max(1e-9, e.abs() * 1e-9)
        }
        (Value::F64(a), Json::Number(b)) => {
            let e = b.as_f64().unwrap_or(f64::NAN);
            (a - e).abs() <= f64::max(1e-9, e.abs() * 1e-9)
        }
        (Value::I64(a), Json::String(b)) => a.to_string() == *b,
        (Value::F64(a), Json::String(b)) => a.to_string() == *b,
        (a, b) => a.to_string() == b.as_str().unwrap_or_default(),
    }
}

/// 命名参数 → 位置参数（`:name` 改写成 `?`）。
///
/// 参数值按占位符**出现顺序**收集 —— 与行为规范 B24 的核心约束一致。
fn to_positional(sql: &str, params: Option<&Json>) -> (String, Vec<Value>) {
    let named = match params {
        Some(Json::Object(map)) => map,
        _ => return (sql.to_string(), Vec::new()),
    };
    let mut out = String::with_capacity(sql.len());
    let mut values = Vec::new();
    let bytes = sql.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'\'' {
            let end = end_of_quoted(sql, i);
            out.push_str(&sql[i..end]);
            i = end;
            continue;
        }
        if c == b':' {
            if i + 1 < bytes.len() && bytes[i + 1] == b':' {
                out.push_str("::");
                i += 2;
                continue;
            }
            let mut j = i + 1;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            let name = &sql[i + 1..j];
            if name.is_empty() {
                out.push(c as char);
                i += 1;
                continue;
            }
            out.push('?');
            values.push(named.get(name).map(to_value).unwrap_or(Value::Null));
            i = j;
            continue;
        }
        out.push(c as char);
        i += 1;
    }
    (out, values)
}

/// 引号段结束位置（不含结束引号）。
fn end_of_quoted(sql: &str, start: usize) -> usize {
    let bytes = sql.as_bytes();
    let mut i = start + 1;
    while i < bytes.len() {
        if bytes[i] == b'\'' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'\'' {
                i += 2;
                continue;
            }
            return i + 1;
        }
        i += 1;
    }
    bytes.len()
}

/// 构造带参数的 SQL。
fn sql_with(text: String, params: Vec<Value>) -> Sql {
    Sql {
        text,
        params,
        warnings: Vec::new(),
        table: None,
    }
}

/// 按分号切分多语句脚本。
fn split_script(sql: &str) -> Vec<String> {
    sql.split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// 建一个新会话并灌好语料的表结构与种子数据。
fn new_session(corpus: &Json) -> Session<SqliteDriver> {
    let mut db = Session::new(SqliteDriver::open_in_memory().expect("打开 SQLite 失败"));
    // 外键约束默认不强制：rusqlite 默认开，Python / PHP / Java / Go 侧的 SQLite 默认关。
    // 语料按「默认不强制」编写（否则删子行会被父表引用挡住），这里对齐到同一口径。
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

/// 用表达式 API 构造语句（语料里只有 in_expanding 一种）。
fn build_expr_statement(spec: &Json) -> Sql {
    let expr = spec.get("expr").expect("语句缺少 expr");
    let kind = expr.get("kind").and_then(Json::as_str).unwrap_or("");
    assert_eq!(kind, "in_expanding", "未知的 expr kind：{}", kind);
    let column = expr.get("column").and_then(Json::as_str).unwrap_or("id");
    let param = expr.get("param").and_then(Json::as_str).unwrap_or("ids");
    let values: Vec<i64> = spec
        .get("params")
        .and_then(|p| p.get(param))
        .and_then(Json::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|v| v.as_i64())
                .collect::<Vec<i64>>()
        })
        .unwrap_or_default();
    // text() 不展开 IN :ids，必须走表达式 API
    let col: Column<i64> = match column {
        "id" => CorpusUser::id(),
        other => panic!("未知的列：{}", other),
    };
    rsbatis::select::<CorpusUser>()
        .column("id")
        .filter(col.in_(values))
        .build(Dialect::Sqlite)
}

/// 语句的期望行（JSON 形态）。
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
fn assert_rows(id: &str, actual: &[rsbatis::Row], spec: &Json) {
    let expected = expected_rows(spec);
    if let Some(want) = spec
        .get("expect")
        .and_then(|e| e.get("rowcount"))
        .and_then(Json::as_i64)
    {
        assert_eq!(want as usize, actual.len(), "{}：行数不符", id);
    }
    assert_eq!(
        expected.len(),
        actual.len(),
        "{}：行数不符（期望 {:?}）",
        id,
        expected
    );
    for (i, want_row) in expected.iter().enumerate() {
        let values = actual[i].values();
        assert_eq!(want_row.len(), values.len(), "{}：第 {} 行列数不符", id, i);
        for (c, want) in want_row.iter().enumerate() {
            assert!(
                value_equals(&values[c], want),
                "{}：第 {} 行第 {} 列不符，期望 {} 实际 {}",
                id,
                i,
                c,
                want,
                values[c]
            );
        }
    }
}

/// 断言标量与语料期望一致。
fn assert_scalar(id: &str, actual: Option<&Value>, spec: &Json) {
    let want = spec
        .get("expect")
        .and_then(|e| e.get("value"))
        .cloned()
        .unwrap_or(Json::Null);
    match actual {
        Some(v) => assert!(
            value_equals(v, &want),
            "{}：标量不符，期望 {} 实际 {}",
            id,
            want,
            v
        ),
        None => assert!(want.is_null(), "{}：标量不符，期望 {} 实际 NULL", id, want),
    }
}

/// 执行一条语料语句并断言结果。
fn run_statement(corpus: &Json, spec: &Json) {
    let id = spec
        .get("id")
        .and_then(Json::as_str)
        .unwrap_or("?")
        .to_string();
    let exec = spec.get("exec").and_then(Json::as_str).unwrap_or("execute");
    let params = spec.get("params");
    let mut db = new_session(corpus);

    match exec {
        "script" => {
            let script = spec.get("sql").and_then(Json::as_str).unwrap_or("");
            for part in split_script(script) {
                db.driver_mut()
                    .execute_batch(&part)
                    .unwrap_or_else(|e| panic!("{}：执行脚本片段失败 {}", id, e));
            }
        }
        "driver" => {
            // 位置参数（? 占位符）
            let sql_text = spec.get("sql").and_then(Json::as_str).unwrap_or("");
            let values: Vec<Value> = params
                .and_then(Json::as_array)
                .map(|items| items.iter().map(to_value).collect())
                .unwrap_or_default();
            let rows = db
                .fetch(sql_with(sql_text.to_string(), values))
                .unwrap_or_else(|e| panic!("{}：查询失败 {}", id, e));
            if spec.get("expect_kind").and_then(Json::as_str) == Some("scalar") {
                let first = rows.first().and_then(|r| r.values().first());
                assert_scalar(&id, first, spec);
            } else {
                assert_rows(&id, &rows, spec);
            }
        }
        "executemany" => {
            if let Some(items) = params.and_then(Json::as_array) {
                for item in items {
                    let (text, values) = to_positional(
                        spec.get("sql").and_then(Json::as_str).unwrap_or(""),
                        Some(item),
                    );
                    db.execute(sql_with(text, values))
                        .unwrap_or_else(|e| panic!("{}：批量执行失败 {}", id, e));
                }
            }
        }
        "rows" => {
            let rows = if spec.get("expr").is_some() {
                // 表达式 API 构造的语句（IN 列表展开）
                db.fetch(build_expr_statement(spec))
                    .unwrap_or_else(|e| panic!("{}：查询失败 {}", id, e))
            } else {
                let (text, values) =
                    to_positional(spec.get("sql").and_then(Json::as_str).unwrap_or(""), params);
                db.fetch(sql_with(text, values))
                    .unwrap_or_else(|e| panic!("{}：查询失败 {}", id, e))
            };
            assert_rows(&id, &rows, spec);
        }
        "scalar" => {
            let (text, values) =
                to_positional(spec.get("sql").and_then(Json::as_str).unwrap_or(""), params);
            let rows = db
                .fetch(sql_with(text, values))
                .unwrap_or_else(|e| panic!("{}：查询失败 {}", id, e));
            let first = rows.first().and_then(|r| r.values().first());
            assert_scalar(&id, first, spec);
        }
        _ => {
            let (text, values) =
                to_positional(spec.get("sql").and_then(Json::as_str).unwrap_or(""), params);
            let affected = db
                .execute(sql_with(text, values))
                .unwrap_or_else(|e| panic!("{}：执行失败 {}", id, e));
            if let Some(want) = spec
                .get("expect")
                .and_then(|e| e.get("rowcount"))
                .and_then(Json::as_i64)
            {
                assert_eq!(want as usize, affected, "{}：受影响行数不符", id);
            }
        }
    }

    // 执行后复查
    if let Some(verify) = spec.get("verify") {
        if let Some(setup) = verify.get("setup").and_then(Json::as_array) {
            let mut script = String::new();
            for item in setup {
                if let Some(text) = item.as_str() {
                    script.push_str(text);
                    script.push(';');
                }
            }
            db.driver_mut()
                .execute_batch(&script)
                .unwrap_or_else(|e| panic!("{}：verify 前置语句失败 {}", id, e));
        }
        let (text, values) = to_positional(
            verify.get("sql").and_then(Json::as_str).unwrap_or(""),
            verify.get("params"),
        );
        let mode = verify.get("exec").and_then(Json::as_str).unwrap_or("rows");
        if mode == "scalar" {
            let rows = db
                .fetch(sql_with(text, values))
                .unwrap_or_else(|e| panic!("{}：verify 查询失败 {}", id, e));
            let first = rows.first().and_then(|r| r.values().first());
            assert_scalar(&format!("verify[{}]", id), first, verify);
        } else if mode == "execute" {
            let affected = db
                .execute(sql_with(text, values))
                .unwrap_or_else(|e| panic!("{}：verify 执行失败 {}", id, e));
            if let Some(want) = verify
                .get("expect")
                .and_then(|e| e.get("rowcount"))
                .and_then(Json::as_i64)
            {
                assert_eq!(want as usize, affected, "verify[{}]：受影响行数不符", id);
            }
        } else {
            let rows = db
                .fetch(sql_with(text, values))
                .unwrap_or_else(|e| panic!("{}：verify 查询失败 {}", id, e));
            assert_rows(&format!("verify[{}]", id), &rows, verify);
        }
    }
}

#[test]
fn sql_corpus_executes_like_python() {
    let corpus = load_corpus();
    let statements = corpus
        .get("statements")
        .and_then(Json::as_array)
        .cloned()
        .unwrap_or_default();
    let mut executed = 0usize;
    for spec in statements {
        let dialect = spec.get("dialect").and_then(Json::as_str).unwrap_or("");
        if dialect != "portable" && dialect != "sqlite" {
            continue;
        }
        executed += 1;
        run_statement(&corpus, &spec);
    }
    assert!(executed > 0, "没有可执行语句");
    println!("corpus statements: {}", executed);
}
