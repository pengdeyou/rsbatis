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
    /// 乐观锁（行为规范 B13）：版本列 + 调用方读到的版本值。
    /// 更新时版本 `+1`，且 WHERE 带 `版本 = 原值`。
    pub(crate) version: Option<(&'static str, i64)>,
    /// 逻辑删除的「已删除」值。
    pub(crate) soft_delete_deleted: i64,
    /// 逻辑删除的「未删除」值。
    pub(crate) soft_delete_alive: i64,
}

impl UpdateStmt {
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
            sets: Vec::new(),
            filter: None,
            returning: Vec::new(),
            soft_delete: None,
            restore: false,
            version: None,
            soft_delete_deleted: 1,
            soft_delete_alive: 0,
        }
    }

    /// 乐观锁（行为规范 B13）：版本列 + 原版本值。
    ///
    /// 渲染成 `SET 版本 = 版本 + 1 WHERE … AND 版本 = ?`；
    /// 版本不匹配时影响行数为 0（不报错）。
    pub fn version(mut self, column: &'static str, current: i64) -> Self {
        self.version = Some((column, current));
        self
    }

    /// 逻辑删除列：更新只作用于未删除的行。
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

    /// 恢复（行为规范 B12）：把逻辑删除列置回未删除值，且只作用于已删除的行。
    pub fn restore(mut self, column: &'static str) -> Self {
        self.soft_delete = Some(column);
        self.restore = true;
        // 恢复本身就是一次赋值：逻辑删除列 → 未删除值（0）
        self.sets.push((column, Value::I64(self.soft_delete_alive)));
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

        let mut first = true;
        for (c, v) in self.sets.iter() {
            if !first {
                out.push_str(", ");
            }
            first = false;
            out.push_str(&d.quote(c));
            out.push_str(" = ");
            params.push(v.clone());
            out.push_str(&d.placeholder(params.len()));
        }
        // 乐观锁：版本列 +1
        if let Some((col, _)) = &self.version {
            if !first {
                out.push_str(", ");
            }
            out.push_str(&d.quote(col));
            out.push_str(" = ");
            let inc = Expr::arith(
                crate::expr::ArithOp::Add,
                Expr::col(self.table, col),
                Expr::lit(1i64),
            );
            render_expr(&inc, d, &mut out, &mut params, &mut warnings, 0);
        }

        // 乐观锁：WHERE 带「版本 = 原值」（版本不匹配 → 影响行数 0）
        let version_scope = self.version.map(|(col, current)| {
            Expr::cmp(
                crate::expr::BinOp::Eq,
                Expr::col(self.table, col),
                Expr::lit(current),
            )
        });
        // 逻辑删除：只改「未删除」的行；恢复模式只改「已删除」的行
        let scope = self.soft_delete.map(|col| {
            let value = if self.restore {
                self.soft_delete_deleted
            } else {
                self.soft_delete_alive
            };
            Expr::cmp(
                crate::expr::BinOp::Eq,
                Expr::col(self.table, col),
                Expr::lit(value),
            )
        });
        let mut conditions: Vec<Expr> = Vec::new();
        if let Some(f) = &self.filter {
            conditions.push(f.clone());
        }
        if let Some(a) = scope {
            conditions.push(a);
        }
        if let Some(v) = version_scope {
            conditions.push(v);
        }
        match conditions.len() {
            0 => {
                // 不阻止全表更新，但必须让调用方知道
                warnings.push("UPDATE 没有 WHERE 条件，将更新整张表".to_string());
            }
            1 => {
                out.push_str(" WHERE ");
                render_expr(&conditions[0], d, &mut out, &mut params, &mut warnings, 0);
            }
            _ => {
                out.push_str(" WHERE ");
                let combined = Expr::and(conditions);
                render_expr(&combined, d, &mut out, &mut params, &mut warnings, 0);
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
            table: Some(self.table),
        }
    }
}
