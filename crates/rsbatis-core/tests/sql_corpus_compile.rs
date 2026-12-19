//! 跨语言 SQL 语料对照 · 编译层。
//!
//! 语料本体是工作区根下的 `sql_corpus/corpus.json`（语言无关），与 PyBatis /
//! jBatis / pbatis / gbatis 侧是同一份内容。
//!
//! 这里做两件事：
//!
//! 1. 同一批语句按各方言渲染 —— 参数占位符转成方言**原生风格**
//!    （SQLite `?`、MySQL `?`、PostgreSQL `$N`），验证占位符确实被替换；
//! 2. 方言专属语法片段齐全（语料的 `expect_contains` 字段）。

use std::fs;
use std::path::PathBuf;

use rsbatis_core::{Column, Dialect, SelectStmt};
use serde_json::Value as Json;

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

/// 语料方言名 → rsbatis 方言。
///
/// rsbatis 只有 SQLite / MySQL / PostgreSQL 三个方言；
/// Oracle / SQL Server 的语句只做片段校验（与 Go 侧同一口径）。
fn dialect_for(name: &str) -> Option<Dialect> {
    match name {
        "mysql" => Some(Dialect::MySql),
        "postgresql" => Some(Dialect::Postgres),
        "sqlite" | "portable" => Some(Dialect::Sqlite),
        _ => None,
    }
}

/// 命名参数 → 位置参数（`:name` 改写成 `?`）。
fn to_positional(sql: &str) -> String {
    let bytes = sql.as_bytes();
    let mut out = String::with_capacity(sql.len());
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
            if j == i + 1 {
                out.push(c as char);
                i += 1;
                continue;
            }
            out.push('?');
            i = j;
            continue;
        }
        out.push(c as char);
        i += 1;
    }
    out
}

/// 把 `?` 换成方言的原生占位符（编号从 1 开始）。
fn rewrite_placeholders(sql: &str, dialect: Dialect) -> String {
    let mut out = String::with_capacity(sql.len());
    let bytes = sql.as_bytes();
    let mut i = 0usize;
    let mut index = 1usize;
    while i < bytes.len() {
        if bytes[i] == b'\'' {
            let end = end_of_quoted(sql, i);
            out.push_str(&sql[i..end]);
            i = end;
            continue;
        }
        if bytes[i] == b'?' {
            out.push_str(&dialect.placeholder(index));
            index += 1;
            i += 1;
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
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

/// 用表达式 API 构造语句（语料里只有 in_expanding 一种）。
fn build_expr_statement(spec: &Json, dialect: Dialect) -> String {
    let expr = spec.get("expr").expect("语句缺少 expr");
    let kind = expr.get("kind").and_then(Json::as_str).unwrap_or("");
    assert_eq!(kind, "in_expanding", "未知的 expr kind：{}", kind);
    // Column::new 要 'static 表名/列名，这里与语料的 expr 白名单对齐
    let table = match expr.get("table").and_then(Json::as_str) {
        Some("t_user") => "t_user",
        other => panic!("未知的表：{:?}", other),
    };
    let column = match expr.get("column").and_then(Json::as_str) {
        Some("id") => "id",
        other => panic!("未知的列：{:?}", other),
    };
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
    let col: Column<i64> = Column::new(table, column);
    SelectStmt::new(table)
        .column(column)
        .filter(col.in_(values))
        .build(dialect)
        .text
}

#[test]
fn sql_corpus_compiles_for_dialect() {
    let corpus = load_corpus();
    let statements = corpus
        .get("statements")
        .and_then(Json::as_array)
        .cloned()
        .unwrap_or_default();
    let mut checked = 0usize;
    for spec in statements {
        let id = spec.get("id").and_then(Json::as_str).unwrap_or("?");
        let dialect_name = spec
            .get("dialect")
            .and_then(Json::as_str)
            .unwrap_or("portable");
        let dialect = dialect_for(dialect_name);
        let rendered = match dialect {
            Some(dialect) => {
                let rendered = if spec.get("expr").is_some() {
                    build_expr_statement(&spec, dialect)
                } else {
                    let sql = spec.get("sql").and_then(Json::as_str).unwrap_or("");
                    // 先把命名参数改成位置参数，再按方言风格换占位符
                    rewrite_placeholders(&to_positional(sql), dialect)
                };
                assert!(!rendered.trim().is_empty(), "{}：渲染结果为空", id);
                // 方言原生风格不是 '?' 时，渲染后不应再有裸 '?'
                if dialect.placeholder(1) != "?" {
                    assert!(
                        !rendered.contains('?'),
                        "{}：{} 方言未替换占位符：{}",
                        id,
                        dialect_name,
                        rendered
                    );
                }
                rendered
            }
            None => {
                // rsbatis 没有该方言：只校验片段
                spec.get("sql")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string()
            }
        };
        if let Some(fragments) = spec.get("expect_contains").and_then(Json::as_array) {
            for fragment in fragments {
                let want = fragment.as_str().unwrap_or("");
                // 语料里的 '%s' 表示「该方言的原生占位符」
                let want = if want == "%s" {
                    dialect
                        .map(|d| d.placeholder(1))
                        .unwrap_or_else(|| "%s".to_string())
                } else {
                    want.to_string()
                };
                assert!(
                    rendered.contains(&want),
                    "{}：渲染结果缺少片段 {:?}，实际={}",
                    id,
                    want,
                    rendered
                );
            }
        }
        checked += 1;
    }
    assert!(checked > 0, "没有语料语句");
    println!("corpus statements: {}", checked);
}
