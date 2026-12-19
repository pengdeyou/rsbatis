use super::*;

// ============================ DELETE ============================

#[derive(Clone, Debug)]
pub struct DeleteStmt {
    pub(crate) table: &'static str,
    pub(crate) filter: Option<Expr>,
    pub(crate) returning: Vec<&'static str>,
    /// 逻辑删除列（行为规范 B10~B12）。有值时 DELETE 渲染成
    /// `UPDATE 表 SET 列 = 1 WHERE … AND 列 = 0`。
    pub(crate) soft_delete: Option<&'static str>,
    /// 逻辑删除的「已删除」值。
    pub(crate) soft_delete_deleted: i64,
    /// 逻辑删除的「未删除」值。
    pub(crate) soft_delete_alive: i64,
}

impl DeleteStmt {
    /// 语句写入的表（行为规范 B21：缓存失效用）。
    pub fn table(&self) -> &'static str {
        self.table
    }

    /// 换成另一张物理表（水平分片用：逻辑表 → 物理分片表）。
    pub fn set_table(mut self, table: &'static str) -> Self {
        self.table = table;
        self
    }

    pub fn new(table: &'static str) -> Self {
        Self {
            table,
            filter: None,
            returning: Vec::new(),
            soft_delete: None,
            soft_delete_deleted: 1,
            soft_delete_alive: 0,
        }
    }

    /// 逻辑删除列。设置后删除转为更新该列。
    pub fn soft_delete(mut self, column: &'static str) -> Self {
        self.soft_delete = Some(column);
        self
    }

    /// 逻辑删除的取值（已删除值 / 未删除值）。
    pub fn soft_delete_values(mut self, deleted: i64, alive: i64) -> Self {
        self.soft_delete_deleted = deleted;
        self.soft_delete_alive = alive;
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
        let mut params = Vec::new();
        let mut warnings = Vec::new();

        // 逻辑删除：DELETE 转成 UPDATE（行为规范 B11）
        if let Some(col) = self.soft_delete {
            let mut out = String::from("UPDATE ");
            out.push_str(&d.quote(self.table));
            out.push_str(" SET ");
            out.push_str(&d.quote(col));
            out.push_str(" = ");
            out.push_str(&self.soft_delete_deleted.to_string());
            // 只改「未删除」的行（未删除值 0，已删除值 1）
            let alive = Expr::cmp(
                crate::expr::BinOp::Eq,
                Expr::col(self.table, col),
                Expr::lit(self.soft_delete_alive),
            );
            let filter = match &self.filter {
                Some(f) => Expr::and(vec![f.clone(), alive]),
                None => alive,
            };
            out.push_str(" WHERE ");
            render_expr(&filter, d, &mut out, &mut params, &mut warnings, 0);
            return Sql {
                text: out,
                params,
                warnings,
                table: Some(self.table),
            };
        }

        let mut out = String::from("DELETE FROM ");
        out.push_str(&d.quote(self.table));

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
            table: Some(self.table),
        }
    }
}
