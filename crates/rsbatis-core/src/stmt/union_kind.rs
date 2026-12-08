/// 集合运算的类型。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnionKind {
    /// `UNION`：去重合并。
    Distinct,
    /// `UNION ALL`：保留重复（更快，绝大多数"合并统计"场景要的是它）。
    All,
    /// `INTERSECT`：交集（两边都有的行）。
    Intersect,
    /// `EXCEPT`：差集（左边有、右边没有的行）。
    Except,
}

impl UnionKind {
    pub fn as_sql(&self) -> &'static str {
        match self {
            UnionKind::Distinct => "UNION",
            UnionKind::All => "UNION ALL",
            UnionKind::Intersect => "INTERSECT",
            UnionKind::Except => "EXCEPT",
        }
    }
}
