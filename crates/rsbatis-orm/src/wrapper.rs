//! MyBatis-Plus 风格的链式条件构造器。
//!
//! 目标：**各语言的快捷方法名字与语义一致** ✓
//! —— 换语言时不用重新学一遍 ✓（规范见 gbatis 仓库的 `WRAPPER.md` ✓）。
//!
//! Rust 没有方法引用 ✓ 所以列名用 `&'static str` ✓
//! （对应 MP 的 Lambda 风格 ✓ 在 Java 里是 `User::getName` ✓）。
//!
//! 用法：
//!
//! ```ignore
//! let w = QueryWrapper::new()
//!     .eq("status", 1i64)
//!     .like("name", "张%")
//!     .in_list("id", vec![1i64, 2, 3])
//!     .order_by_asc(&["created_at"]);
//! let users = session.select_list(&User::TABLE, w.exprs()).await?;
//! ```

use rsbatis_core::{BinOp, Expr, Value};

/// 查询条件构造器（对应 MP 的 `QueryWrapper` ✓）。
///
/// 方法名与 MyBatis-Plus 一致 ✓；`like` 不自动加 `%` ✓
/// （要左模糊用 `like_left` ✓ 右模糊用 `like_right` ✓）。
#[derive(Debug, Default, Clone)]
pub struct QueryWrapper {
    conditions: Vec<Expr>,
    /// OR 分组：组内 AND，组之间 OR（MP 的 `or()` 语义 ✓）。
    or_groups: Vec<Vec<Expr>>,
    selects: Vec<&'static str>,
    order_by: Vec<&'static str>,
    group_by: Vec<&'static str>,
    having: Vec<Expr>,
    last_sql: Option<String>,
    /// 排序方向（`true` = 降序 ✓）。
    desc: bool,
}

impl QueryWrapper {
    /// 新建查询条件构造器。
    pub fn new() -> Self {
        Self::default()
    }

    // ---------- 条件 ----------

    // ---------- 投影与排序 ----------

    /// 指定查询列。
    pub fn select(mut self, columns: &[&'static str]) -> Self {
        self.selects.extend_from_slice(columns);
        self
    }

    /// 升序排序。
    pub fn order_by_asc(mut self, columns: &[&'static str]) -> Self {
        self.order_by.extend_from_slice(columns);
        self
    }

    /// 降序排序。
    pub fn order_by_desc(mut self, columns: &[&'static str]) -> Self {
        for column in columns {
            self.order_by.push(column);
        }
        self.desc = true;
        self
    }

    /// 分组。
    pub fn group_by(mut self, columns: &[&'static str]) -> Self {
        self.group_by.extend_from_slice(columns);
        self
    }

    /// 分组后过滤。
    pub fn having(mut self, condition: Expr) -> Self {
        self.having.push(condition);
        self
    }

    /// 追加到 SQL 末尾的片段（如 `LIMIT 1` ✓）。
    pub fn last(mut self, sql: impl Into<String>) -> Self {
        self.last_sql = Some(sql.into());
        self
    }

    // ---------- 输出 ----------

    /// 返回条件表达式列表（可直接喂给查询函数 ✓）。
    ///
    /// OR 分组会被包成一个 `(... OR ...)` 表达式 ✓ 追加在最后 ✓
    /// —— 语义是「前面的条件 OR 这一组」✓ 与 MP 一致 ✓。
    pub fn exprs(&self) -> Vec<Expr> {
        let mut out = self.conditions.clone();
        for group in &self.or_groups {
            if group.len() == 1 {
                out.push(group[0].clone());
                continue;
            }
            out.push(Expr::or(group.clone()));
        }
        out
    }

    /// AND 条件（不含 OR 分组 ✓）。
    pub fn conditions(&self) -> &[Expr] {
        &self.conditions
    }

    /// 查询列。
    pub fn selects(&self) -> &[&'static str] {
        &self.selects
    }

    /// 排序列。
    pub fn order_by(&self) -> &[&'static str] {
        &self.order_by
    }

    /// 排序方向（`true` = 降序 ✓）。
    pub fn is_desc(&self) -> bool {
        self.desc
    }

    /// 分组列。
    pub fn group_by_columns(&self) -> &[&'static str] {
        &self.group_by
    }

    /// 分组后过滤条件。
    pub fn having_conditions(&self) -> &[Expr] {
        &self.having
    }

    /// 末尾 SQL 片段。
    pub fn last_sql(&self) -> Option<&str> {
        self.last_sql.as_deref()
    }

    /// 是否没有任何条件。
    pub fn is_empty(&self) -> bool {
        self.conditions.is_empty() && self.or_groups.is_empty()
    }

    /// 追加一个 AND 条件（内部用 ✓）。
    fn push_query(&mut self, e: Expr) {
        self.conditions.push(e);
    }

    /// 追加一个 OR 分组（内部用 ✓）。
    fn push_or(&mut self, conditions: Vec<Expr>) {
        if !conditions.is_empty() {
            self.or_groups.push(conditions);
        }
    }
}

/// 比较表达式。
fn cmp(op: BinOp, column: &'static str, value: Value) -> Expr {
    Expr::cmp(op, Expr::bare_col(column), Expr::Val(value))
}

/// 更新条件构造器（对应 MP 的 `UpdateWrapper` ✓）。
///
/// 条件方法与 `QueryWrapper` **同一套** ✓（链式写法 ✓ Rust 按值传递 ✓）。
#[derive(Debug, Default, Clone)]
pub struct UpdateWrapper {
    query: QueryWrapper,
    sets: Vec<(&'static str, Value)>,
    set_sql: Vec<(&'static str, String)>,
}

/// 把条件方法同时挂到 `QueryWrapper` 与 `UpdateWrapper` 上（避免写两遍 ✓）。
macro_rules! wrapper_conditions {
    ($ty:ty) => {
        impl $ty {
            /// 等于。
            pub fn eq(mut self, column: &'static str, value: impl Into<Value>) -> Self {
                self.push_query(cmp(BinOp::Eq, column, value.into()));
                self
            }

            /// 不等于。
            pub fn ne(mut self, column: &'static str, value: impl Into<Value>) -> Self {
                self.push_query(cmp(BinOp::Ne, column, value.into()));
                self
            }

            /// 大于。
            pub fn gt(mut self, column: &'static str, value: impl Into<Value>) -> Self {
                self.push_query(cmp(BinOp::Gt, column, value.into()));
                self
            }

            /// 大于等于。
            pub fn ge(mut self, column: &'static str, value: impl Into<Value>) -> Self {
                self.push_query(cmp(BinOp::Ge, column, value.into()));
                self
            }

            /// 小于。
            pub fn lt(mut self, column: &'static str, value: impl Into<Value>) -> Self {
                self.push_query(cmp(BinOp::Lt, column, value.into()));
                self
            }

            /// 小于等于。
            pub fn le(mut self, column: &'static str, value: impl Into<Value>) -> Self {
                self.push_query(cmp(BinOp::Le, column, value.into()));
                self
            }

            /// 模糊匹配（不自动加 `%` ✓ 与 MP 一致 ✓）。
            pub fn like(mut self, column: &'static str, pattern: impl Into<String>) -> Self {
                self.push_query(Expr::Like {
                    expr: Box::new(Expr::bare_col(column)),
                    pattern: pattern.into(),
                    negated: false,
                });
                self
            }

            /// 左模糊（自动在左边加 `%` ✓）。
            pub fn like_left(mut self, column: &'static str, pattern: impl Into<String>) -> Self {
                let pattern: String = pattern.into();
                self.push_query(Expr::Like {
                    expr: Box::new(Expr::bare_col(column)),
                    pattern: format!("%{}", pattern),
                    negated: false,
                });
                self
            }

            /// 右模糊（自动在右边加 `%` ✓）。
            pub fn like_right(mut self, column: &'static str, pattern: impl Into<String>) -> Self {
                let pattern: String = pattern.into();
                self.push_query(Expr::Like {
                    expr: Box::new(Expr::bare_col(column)),
                    pattern: format!("{}%", pattern),
                    negated: false,
                });
                self
            }

            /// 不模糊匹配。
            pub fn not_like(mut self, column: &'static str, pattern: impl Into<String>) -> Self {
                self.push_query(Expr::Like {
                    expr: Box::new(Expr::bare_col(column)),
                    pattern: pattern.into(),
                    negated: true,
                });
                self
            }

            /// 在集合内。
            pub fn in_list(mut self, column: &'static str, values: Vec<Value>) -> Self {
                self.push_query(Expr::InList {
                    expr: Box::new(Expr::bare_col(column)),
                    values,
                    negated: false,
                });
                self
            }

            /// 不在集合内。
            pub fn not_in_list(mut self, column: &'static str, values: Vec<Value>) -> Self {
                self.push_query(Expr::InList {
                    expr: Box::new(Expr::bare_col(column)),
                    values,
                    negated: true,
                });
                self
            }

            /// 在区间内（含边界 ✓）。
            pub fn between(mut self, column: &'static str, lo: Value, hi: Value) -> Self {
                self.push_query(Expr::Between {
                    expr: Box::new(Expr::bare_col(column)),
                    low: lo,
                    high: hi,
                    negated: false,
                });
                self
            }

            /// 不在区间内。
            pub fn not_between(mut self, column: &'static str, lo: Value, hi: Value) -> Self {
                self.push_query(Expr::Between {
                    expr: Box::new(Expr::bare_col(column)),
                    low: lo,
                    high: hi,
                    negated: true,
                });
                self
            }

            /// 为空。
            pub fn is_null(mut self, column: &'static str) -> Self {
                self.push_query(Expr::IsNull {
                    expr: Box::new(Expr::bare_col(column)),
                    negated: false,
                });
                self
            }

            /// 不为空。
            pub fn is_not_null(mut self, column: &'static str) -> Self {
                self.push_query(Expr::IsNull {
                    expr: Box::new(Expr::bare_col(column)),
                    negated: true,
                });
                self
            }

            /// 追加一批条件（AND）。
            pub fn and(mut self, conditions: Vec<Expr>) -> Self {
                for c in conditions {
                    self.push_query(c);
                }
                self
            }

            /// 追加一批条件（OR）：这一组与前面所有条件 OR ✓。
            pub fn or(mut self, conditions: Vec<Expr>) -> Self {
                self.push_or(conditions);
                self
            }

            /// 取反。
            pub fn not(mut self, condition: Expr) -> Self {
                self.push_query(Expr::Not(Box::new(condition)));
                self
            }
        }
    };
}

wrapper_conditions!(QueryWrapper);
wrapper_conditions!(UpdateWrapper);

impl UpdateWrapper {
    /// 新建更新条件构造器。
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置列值。
    pub fn set(mut self, column: &'static str, value: impl Into<Value>) -> Self {
        self.sets.push((column, value.into()));
        self
    }

    /// 仅当值为 `None` 时不设置（MP 的 `setIfPresent` ✓）。
    pub fn set_if_present(mut self, column: &'static str, value: Option<Value>) -> Self {
        if let Some(value) = value {
            self.sets.push((column, value));
        }
        self
    }

    /// 用原生 SQL 设置列（如 `counter = counter + 1` ✓）。
    pub fn set_sql(mut self, column: &'static str, sql: impl Into<String>) -> Self {
        self.set_sql.push((column, sql.into()));
        self
    }

    /// 列自增。
    pub fn incr(mut self, column: &'static str, step: i64) -> Self {
        self.set_sql
            .push((column, format!("{} + {}", column, step)));
        self
    }

    /// 列自减。
    pub fn decr(mut self, column: &'static str, step: i64) -> Self {
        self.set_sql
            .push((column, format!("{} - {}", column, step)));
        self
    }

    /// 条件表达式列表。
    pub fn exprs(&self) -> Vec<Expr> {
        self.query.exprs()
    }

    /// 设置的列值。
    pub fn sets(&self) -> &[(&'static str, Value)] {
        &self.sets
    }

    /// 用原生 SQL 设置的列。
    pub fn set_sql_map(&self) -> &[(&'static str, String)] {
        &self.set_sql
    }

    /// 是否设置了任何列。
    pub fn has_set(&self) -> bool {
        !self.sets.is_empty() || !self.set_sql.is_empty()
    }

    /// 追加一个 AND 条件（内部用 ✓）。
    fn push_query(&mut self, e: Expr) {
        self.query.conditions.push(e);
    }

    /// 追加一个 OR 分组（内部用 ✓）。
    fn push_or(&mut self, conditions: Vec<Expr>) {
        if !conditions.is_empty() {
            self.query.or_groups.push(conditions);
        }
    }
}
