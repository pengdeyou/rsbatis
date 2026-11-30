use super::*;

// ============================ DELETE ============================

#[derive(Clone, Debug)]
pub struct DeleteStmt {
    pub(crate) table: &'static str,
    pub(crate) filter: Option<Expr>,
    pub(crate) returning: Vec<&'static str>,
}

impl DeleteStmt {
    pub fn new(table: &'static str) -> Self {
        Self {
            table,
            filter: None,
            returning: Vec::new(),
        }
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
        let mut out = String::from("DELETE FROM ");
        out.push_str(&d.quote(self.table));

        let mut params = Vec::new();
        let mut warnings = Vec::new();

        if let Some(f) = &self.filter {
            out.push_str(" WHERE ");
            render_expr(f, d, &mut out, &mut params, &mut warnings, 0);
        } else {
            warnings.push("DELETE 没有 WHERE 条件，将删除整张表的所有行".to_string());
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
