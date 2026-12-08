use super::*;

/// 一次连接。`columns` 用于自动投影（联表时默认把每张表的列都选出来）。
#[derive(Clone, Debug)]
pub struct Join {
    pub kind: JoinKind,
    pub table: &'static str,
    /// 连接源是派生表时放这里：`JOIN (子查询) AS 别名`。
    /// 存在时 `table` 记的是别名（与 `alias` 相同），投影前缀不用另开分支。
    pub sub: Option<Box<SelectStmt>>,
    /// SQL 别名（自连接 / 同表多次连接时必填）。
    pub alias: Option<&'static str>,
    pub columns: Vec<&'static str>,
    pub on: Option<Expr>,
}

impl Join {
    /// 投影前缀：有别名用别名，否则用表名。
    pub(crate) fn prefix(&self) -> &'static str {
        self.alias.unwrap_or(self.table)
    }
}
