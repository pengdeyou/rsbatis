//! 跨语言 Wrapper 语料对照（Rust 侧）。
//!
//! <p>语料本体在 gbatis 仓库的 wrapper_corpus/corpus.json ✓（家族共用同一份 ✓），
//! 本仓库放副本 ✓（wrapper_corpus/corpus.json ✓）。</p>
//!
//! <p>断言的是**结构**（叶子谓词数 + 参数条数与值 + 顺序 ✓）——
//! SQL 文本各语言渲染不同（引号 / 占位符 ✓）所以不断言 SQL 串 ✓。</p>
//!
//! <p>语料是 JSON ✓ 但本 crate 不引 serde ✓ —— 所以用极简的文本解析 ✓
//! （只取用得到的字段 ✓ 语料是自家定的 ✓ 格式可控 ✓）。</p>

use rsbatis_core::Expr;
use rsbatis_core::Value;
use rsbatis_orm::{QueryWrapper, UpdateWrapper};

/// 一条语料。
struct Case {
    id: String,
    kind: String,
    ops: Vec<Op>,
    sets: Vec<Op>,
    leaf_count: usize,
    params: Vec<String>,
    set_count: usize,
}

/// 一条操作。
struct Op {
    op: String,
    column: &'static str,
    value: CorpusValue,
    conditions: Vec<Op>,
    /// 「not」操作带的是**单个** condition 对象（不是数组 ✓）
    condition: Option<Box<Op>>,
}

/// 语料里的值（rsbatis 的 Value 没有列表变体 ✓ 所以自带一个 ✓）。
#[derive(Clone, Debug)]
enum CorpusValue {
    Null,
    Int(i64),
    Text(String),
    List(Vec<CorpusValue>),
}

impl CorpusValue {
    /// 转成 rsbatis 的值（列表要拆开 ✓）。
    fn to_value(&self) -> Value {
        match self {
            CorpusValue::Null => Value::Null,
            CorpusValue::Int(n) => Value::I64(*n),
            CorpusValue::Text(s) => Value::Text(s.clone()),
            CorpusValue::List(items) => Value::Text(
                items
                    .iter()
                    .map(|i| i.to_display())
                    .collect::<Vec<_>>()
                    .join(","),
            ),
        }
    }

    /// 列表元素拆成一个个值（IN 用 ✓）。
    fn to_values(&self) -> Vec<Value> {
        match self {
            CorpusValue::List(items) => items.iter().map(|i| i.to_value()).collect(),
            other => vec![other.to_value()],
        }
    }

    fn to_int(&self) -> i64 {
        match self {
            CorpusValue::Int(n) => *n,
            _ => 0,
        }
    }

    fn to_display(&self) -> String {
        match self {
            CorpusValue::Null => "NULL".to_string(),
            CorpusValue::Int(n) => n.to_string(),
            CorpusValue::Text(s) => s.clone(),
            CorpusValue::List(items) => items
                .iter()
                .map(|i| i.to_display())
                .collect::<Vec<_>>()
                .join(","),
        }
    }
}

/// 语料文件（crate 根的副本 ✓）。
const CORPUS: &str = include_str!("../../../wrapper_corpus/corpus.json");

#[test]
fn query_cases_match_corpus() {
    for case in parse_cases() {
        if case.kind != "query" {
            continue;
        }
        let mut w = QueryWrapper::new();
        apply(&mut w, &case.ops);

        let exprs = w.exprs();
        let leaves: usize = exprs.iter().map(leaf_count).sum();
        assert_eq!(leaves, case.leaf_count, "{} 叶子谓词数不对", case.id);

        let params = params_of(&exprs);
        assert_eq!(
            params.len(),
            case.params.len(),
            "{} 参数个数不对：{:?}",
            case.id,
            params
        );
        for (got, want) in params.iter().zip(case.params.iter()) {
            // debug_literal 给字符串加了引号 ✓ → 比的时候去掉 ✓
            let got = got.trim_matches('\'');
            assert_eq!(got, want, "{} 参数不对：{:?}", case.id, params);
        }
    }
}

#[test]
fn update_cases_match_corpus() {
    for case in parse_cases() {
        if case.kind != "update" {
            continue;
        }
        let mut w = UpdateWrapper::new();
        for s in &case.sets {
            match s.op.as_str() {
                "set" => {
                    w = w.set(s.column, s.value.to_value());
                }
                "set_if_present" => {
                    w = w.set_if_present(s.column, Some(s.value.to_value()));
                }
                "set_if_present_null" => {
                    w = w.set_if_present(s.column, None);
                }
                "incr" => {
                    w = w.incr(s.column, s.value.to_int());
                }
                "decr" => {
                    w = w.decr(s.column, s.value.to_int());
                }
                "set_sql" => {
                    w = w.set_sql(s.column, s.value.to_display());
                }
                other => panic!("未知设置操作：{other}"),
            }
        }
        let actual = w.sets().len() + w.set_sql_map().len();
        assert_eq!(actual, case.set_count, "{} 设置列数不对", case.id);
    }
}

/// 把语料里的操作套到 Wrapper 上。
fn apply(w: &mut QueryWrapper, ops: &[Op]) {
    for op in ops {
        match op.op.as_str() {
            "eq" => {
                *w = w.clone().eq(op.column, op.value.to_value());
            }
            "ne" => {
                *w = w.clone().ne(op.column, op.value.to_value());
            }
            "gt" => {
                *w = w.clone().gt(op.column, op.value.to_value());
            }
            "ge" => {
                *w = w.clone().ge(op.column, op.value.to_value());
            }
            "lt" => {
                *w = w.clone().lt(op.column, op.value.to_value());
            }
            "le" => {
                *w = w.clone().le(op.column, op.value.to_value());
            }
            "like" => {
                *w = w.clone().like(op.column, op.value.to_display());
            }
            "like_left" => {
                *w = w.clone().like_left(op.column, op.value.to_display());
            }
            "like_right" => {
                *w = w.clone().like_right(op.column, op.value.to_display());
            }
            "not_like" => {
                *w = w.clone().not_like(op.column, op.value.to_display());
            }
            "in" => {
                *w = w.clone().in_list(op.column, list_values(&op.value));
            }
            "not_in" => {
                *w = w.clone().not_in_list(op.column, list_values(&op.value));
            }
            "between" => {
                let vals = list_values(&op.value);
                *w = w
                    .clone()
                    .between(op.column, vals[0].clone(), vals[1].clone());
            }
            "is_null" => {
                *w = w.clone().is_null(op.column);
            }
            "is_not_null" => {
                *w = w.clone().is_not_null(op.column);
            }
            "and" => {
                *w = w.clone().and(build_all(&op.conditions));
            }
            "or" => {
                *w = w.clone().or(build_all(&op.conditions));
            }
            "not" => {
                let inner = op
                    .condition
                    .as_ref()
                    .map(|c| build_all(std::slice::from_ref(c))[0].clone())
                    .unwrap_or_else(|| Expr::Val(Value::Null));
                *w = w.clone().not(inner);
            }
            other => panic!("未知操作：{other}"),
        }
    }
}

/// 把一组操作建成表达式。
fn build_all(ops: &[Op]) -> Vec<Expr> {
    let mut w = QueryWrapper::new();
    apply(&mut w, ops);
    w.exprs()
}

/// 列表值拆开（IN 的值是一个列表 ✓）。
fn list_values(value: &CorpusValue) -> Vec<Value> {
    value.to_values()
}

/// 数一个表达式里的叶子谓词数（组算它里面的叶子 ✓）。
fn leaf_count(expr: &Expr) -> usize {
    match expr {
        Expr::And(items) | Expr::Or(items) => items.iter().map(leaf_count).sum(),
        Expr::Not(inner) => leaf_count(inner),
        _ => 1,
    }
}

/// 渲染并取参数。
fn params_of(exprs: &[Expr]) -> Vec<String> {
    let dialect = rsbatis_core::Dialect::Sqlite;
    let mut out = Vec::new();
    let mut offset = 0;
    for e in exprs {
        let mut sql = String::new();
        let mut params = Vec::new();
        let mut warnings = Vec::new();
        rsbatis_core::render_expr(e, dialect, &mut sql, &mut params, &mut warnings, 0);
        offset += params.len();
        for p in params {
            out.push(p.debug_literal());
        }
    }
    out
}

// ---------- 极简 JSON 解析（只够读自家语料 ✓） ----------

fn parse_cases() -> Vec<Case> {
    let cases = find_array(CORPUS, "\"cases\"").expect("语料里没有 cases");
    let mut out = Vec::new();
    for case in split_objects(cases) {
        let id = find_string(case, "\"id\"").unwrap_or_default();
        let kind = find_string(case, "\"kind\"").unwrap_or_else(|| "query".into());
        let ops = parse_ops(find_array(case, "\"ops\"").unwrap_or(""));
        let sets = parse_ops(find_array(case, "\"sets\"").unwrap_or(""));
        let expect = find_object(case, "\"expect\"").unwrap_or("");
        let leaf_count = find_number(expect, "\"leaf_count\"").unwrap_or(0) as usize;
        let params = find_params(expect, "\"params\"");
        let set_count = find_number(expect, "\"set_count\"").unwrap_or(0) as usize;
        out.push(Case {
            id,
            kind,
            ops,
            sets,
            leaf_count,
            params,
            set_count,
        });
    }
    assert!(!out.is_empty(), "语料为空");
    out
}

fn parse_ops(array: &str) -> Vec<Op> {
    split_objects(array).into_iter().map(parse_op).collect()
}

/// 解析一个操作对象。
fn parse_op(obj: &str) -> Op {
    let op = find_string(obj, "\"op\"").unwrap_or_default();
    let column: &'static str = Box::leak(
        find_string(obj, "\"column\"")
            .unwrap_or_default()
            .into_boxed_str(),
    );
    let value = find_value(obj);
    let conditions = match find_array(obj, "\"conditions\"") {
        Some(a) => parse_ops(a),
        None => Vec::new(),
    };
    // 「not」带的是单个 condition 对象 ✓
    let condition = find_object(obj, "\"condition\"").map(|c| Box::new(parse_op(c)));
    Op {
        op,
        column,
        value,
        conditions,
        condition,
    }
}

/// 在文本里找到 key 对应的数组（`[...]` ✓）。
fn find_array<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let Some(pos) = text.find(key) else {
        return None;
    };
    let start = pos + key.len();
    let rest = &text[start..];
    let Some(rel) = rest.find('[') else {
        return None;
    };
    let open = rel + start;
    let bytes = text.as_bytes();
    let mut depth = 0;
    let mut in_string = false;
    let mut escaped = false;
    for i in open..bytes.len() {
        let c = bytes[i] as char;
        if in_string {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&text[open..=i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// 在文本里找到 key 对应的对象（`{...}` ✓）。
fn find_object<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let Some(pos) = text.find(key) else {
        return None;
    };
    let start = pos + key.len();
    let rest = &text[start..];
    let Some(rel) = rest.find('{') else {
        return None;
    };
    let open = rel + start;
    let bytes = text.as_bytes();
    let mut depth = 0;
    let mut in_string = false;
    let mut escaped = false;
    for i in open..bytes.len() {
        let c = bytes[i] as char;
        if in_string {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&text[open..=i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// 拆出对象数组里的每个对象。
fn split_objects(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut in_string = false;
    let mut escaped = false;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if in_string {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        match c {
            '"' => in_string = true,
            '{' => {
                let start = i;
                let mut depth = 0;
                while i < bytes.len() {
                    let ch = bytes[i] as char;
                    if in_string {
                        if escaped {
                            escaped = false;
                        } else if ch == '\\' {
                            escaped = true;
                        } else if ch == '"' {
                            in_string = false;
                        }
                        i += 1;
                        continue;
                    }
                    match ch {
                        '"' => in_string = true,
                        '{' => depth += 1,
                        '}' => {
                            depth -= 1;
                            if depth == 0 {
                                out.push(&text[start..=i]);
                                i += 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                    i += 1;
                }
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    out
}

/// 取 key 对应的字符串值。
fn find_string(text: &str, key: &str) -> Option<String> {
    let start = text.find(key)? + key.len();
    let rest = &text[start..];
    let open = rest.find('"')? + start + 1;
    let bytes = text.as_bytes();
    let mut escaped = false;
    for i in open..bytes.len() {
        let c = bytes[i] as char;
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' => escaped = true,
            '"' => return Some(unescape(&text[open..i])),
            _ => {}
        }
    }
    None
}

/// 取 key 对应的数字值。
fn find_number(text: &str, key: &str) -> Option<i64> {
    let start = text.find(key)? + key.len();
    let rest = &text[start..];
    let begin = rest.find(|c: char| c.is_ascii_digit() || c == '-')? + start;
    let end = rest[begin - start..]
        .find(|c: char| !c.is_ascii_digit() && c != '-' && c != '.')
        .map(|i| begin + i)
        .unwrap_or(text.len());
    text[begin..end].parse().ok()
}

/// 解析值数组（元素可能是数字或字符串 ✓）。
fn parse_value_array(array: &str) -> Vec<CorpusValue> {
    let mut out = Vec::new();
    let mut rest = array;
    loop {
        // 找下一个 " 或数字 ✓
        let str_pos = rest.find('"');
        let num_pos = rest.find(|c: char| c.is_ascii_digit() || c == '-');
        let take_str = match (str_pos, num_pos) {
            (Some(a), Some(b)) => a < b,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => break,
        };
        if take_str {
            let after = &rest[str_pos.unwrap() + 1..];
            let Some(end) = after.find('"') else {
                break;
            };
            out.push(CorpusValue::Text(unescape(&after[..end])));
            rest = &after[end + 1..];
            continue;
        }
        let after = &rest[num_pos.unwrap()..];
        let end = after
            .find(|c: char| !c.is_ascii_digit() && c != '-' && c != '.')
            .unwrap_or(after.len());
        let n: i64 = after[..end].parse().unwrap_or(0);
        out.push(CorpusValue::Int(n));
        rest = &after[end..];
    }
    out
}

/// 取 key 对应的参数数组（元素可能是数字或字符串 ✓）。
fn find_params(text: &str, key: &str) -> Vec<String> {
    let Some(array) = find_array(text, key) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut rest = array;
    while let Some(pos) = rest.find('"') {
        // 字符串元素 ✓
        let after = &rest[pos + 1..];
        let Some(end) = after.find('"') else {
            break;
        };
        out.push(unescape(&after[..end]));
        rest = &after[end + 1..];
        continue;
    }
    // 数字元素 ✓（上面只捞到了字符串 ✓ 这里补数字 ✓）
    let mut out2 = Vec::new();
    let mut rest = array;
    while let Some(pos) = rest.find(|c: char| c.is_ascii_digit() || c == '-') {
        let after = &rest[pos..];
        let end = after
            .find(|c: char| !c.is_ascii_digit() && c != '-' && c != '.')
            .unwrap_or(after.len());
        out2.push(after[..end].to_string());
        rest = &after[end..];
    }
    out2.extend(out);
    out2
}

/// 取 key 对应的字符串数组。
#[allow(dead_code)]
fn find_string_array(text: &str, key: &str) -> Vec<String> {
    let Some(array) = find_array(text, key) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut rest = array;
    while let Some(pos) = rest.find('"') {
        let after = &rest[pos + 1..];
        let Some(end) = after.find('"') else {
            break;
        };
        out.push(unescape(&after[..end]));
        rest = &after[end + 1..];
    }
    out
}

/// 取对象里的 value 字段（数字或字符串或数组 ✓）。
fn find_value(text: &str) -> CorpusValue {
    let Some(start) = text.find("\"value\"") else {
        return CorpusValue::Null;
    };
    // 跳过 key 和冒号 ✓
    let rest = &text[start + "\"value\"".len()..];
    let trimmed = rest.trim_start().trim_start_matches(':').trim_start();
    if trimmed.starts_with('[') {
        // 数组 ✓（元素可能是数字或字符串 ✓）
        let Some(array) = find_array_at(trimmed) else {
            return CorpusValue::Null;
        };
        return CorpusValue::List(parse_value_array(array));
    }
    if trimmed.starts_with('"') {
        let after = &trimmed[1..];
        let end = after.find('"').unwrap_or(0);
        return CorpusValue::Text(unescape(&after[..end]));
    }
    // 数字 ✓
    let digits: String = trimmed
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '.')
        .collect();
    if let Ok(n) = digits.parse::<i64>() {
        return CorpusValue::Int(n);
    }
    CorpusValue::Null
}

/// 取文本里第一个数组（`[...]` ✓）。
fn find_array_at(text: &str) -> Option<&str> {
    let open = text.find('[')?;
    let bytes = text.as_bytes();
    let mut depth = 0;
    let mut in_string = false;
    let mut escaped = false;
    for i in open..bytes.len() {
        let c = bytes[i] as char;
        if in_string {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&text[open..=i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// JSON 字符串转义还原。
fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                if let Ok(code) = u32::from_str_radix(&hex, 16) {
                    if let Some(ch) = char::from_u32(code) {
                        out.push(ch);
                    }
                }
            }
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}
