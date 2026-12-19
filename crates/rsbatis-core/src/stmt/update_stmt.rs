use super::*;

// ============================ UPDATE ============================

#[derive(Clone, Debug)]
pub struct UpdateStmt {
    pub(crate) table: &'static str,
    pub(crate) sets: Vec<(&'static str, Value)>,
    pub(crate) filter: Option<Expr>,
    pub(crate) returning: Vec<&'static str>,
    /// 逻辑删除列（行为规范 B10~B12）。非空时更新只作用于「未删除」的行。
    pub(crate) soft_delete: Option<&'static str>,
    /// 恢复模式：把逻辑删除列置回未删除值（0），且只作用于「已删除」的行。
    pub(crate) restore: bool,
}

impl UpdateStmt {
    pub fn new(table: &'static str) -> Self {
        Self {
            table,
            sets: Vec::new(),
            filter: None,
            returning: Vec::new(),
            soft_delete: None,
            restore: false,
        }
    }

    /// 逻辑删除列：更新只作用于未删除的行。
    pub fn soft_delete(mut self, column: &'static str) -> Self {
        self.soft_delete = Some(column);
        self
    }

    /// 恢复（行为规范 B12）：把逻辑删除列置回未删除值，且只作用于已删除的行。
    pub fn restore(mut self, column: &'static str) -> Self {
        self.soft_delete = Some(column);
        self.restore = true;
        // 恢复本身就是一次赋值：逻辑删除列 → 未删除值（0）
        self.sets.push((column, Value::I64(0)));
        self
    }

    pub fn set<T>(mut self, col: crate::column::Column<T>, v: impl IntoValue<T>) -> Self {
        self.sets.push((col.name(), v.into_value()));
        self
    }

    /// 把一列更新为 NULL。
    pub fn set_null<T>(mut self, col: crate::column::Column<T>) -> Self {
        self.sets.push((col.name(), Value::Null));
        self
    }

    pub fn set_raw(mut self, col: &'static str, v: Value) -> Self {
        self.sets.push((col, v));
        self
    }

    pub fn filter(mut self, e: Expr) -> Self {
        self.filter = Some(e);
        self
    }

    pub fn and_filter(mut self, e: Expr) -> Self {
        self.filter = Some(match self.filter.take() {
            Some(f) => Expr::and(vec![f, e]),
            None => e,
        });
        self
    }

    pub fn returning<I>(mut self, cols: I) -> Self
    where
        I: IntoIterator<Item = &'static str>,
    {
        self.returning.extend(cols);
        self
    }

    pub fn build(&self, d: Dialect) -> Sql {
        let mut out = String::from("UPDATE ");
        out.push_str(&d.quote(self.table));
        out.push_str(" SET ");

        let mut params = Vec::new();
        let mut warnings = Vec::new();

        if self.sets.is_empty() {
            warnings.push("UPDATE 没有任何 SET 赋值，语句将无效".to_string());
        }

        for (i, (c, v)) in self.sets.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&d.quote(c));
            out.push_str(" = ");
            params.push(v.clone());
            out.push_str(&d.placeholder(params.len()));
        }

        // 逻辑删除：只改「未删除」的行；恢复模式只改「已删除」的行
        let scope = self.soft_delete.map(|col| {
            let value = if self.restore { 1i64 } else { 0i64 };
            Expr::cmp(
                crate::expr::BinOp::Eq,
                Expr::col(self.table, col),
                Expr::lit(value),
            )
        });
        match (&self.filter, scope) {
            (Some(f), Some(a)) => {
                out.push_str(" WHERE ");
                let combined = Expr::and(vec![f.clone(), a]);
                render_expr(&combined, d, &mut out, &mut params, &mut warnings, 0);
            }
            (Some(f), None) => {
                out.push_str(" WHERE ");
                render_expr(f, d, &mut out, &mut params, &mut warnings, 0);
            }
            (None, Some(a)) => {
                out.push_str(" WHERE ");
                render_expr(&a, d, &mut out, &mut params, &mut warnings, 0);
            }
            (None, None) => {
                // 不阻止全表更新，但必须让调用方知道
                warnings.push("UPDATE 没有 WHERE 条件，将更新整张表".to_string());
            }
        }

        if !self.returning.is_empty() {
            if d.supports_returning() {
                out.push_str(" RETURNING ");
                for (i, c) in self.returning.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(&d.quote(c));
                }
            } else {
                warnings.push(format!("{} 不支持 RETURNING，已省略", d.name()));
            }
        }

        Sql {
            text: out,
            params,
            warnings,
        }
    }
}
