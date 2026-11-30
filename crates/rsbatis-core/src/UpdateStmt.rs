use super::*;

// ============================ UPDATE ============================

#[derive(Clone, Debug)]
pub struct UpdateStmt {
    pub(crate) table: &'static str,
    pub(crate) sets: Vec<(&'static str, Value)>,
    pub(crate) filter: Option<Expr>,
    pub(crate) returning: Vec<&'static str>,
}

impl UpdateStmt {
    pub fn new(table: &'static str) -> Self {
        Self {
            table,
            sets: Vec::new(),
            filter: None,
            returning: Vec::new(),
        }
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

        if let Some(f) = &self.filter {
            out.push_str(" WHERE ");
            render_expr(f, d, &mut out, &mut params, &mut warnings, 0);
        } else {
            // 不阻止全表更新，但必须让调用方知道
            warnings.push("UPDATE 没有 WHERE 条件，将更新整张表".to_string());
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
