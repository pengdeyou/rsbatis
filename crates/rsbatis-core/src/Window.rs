use super::*;

// ------------- 窗口规格 -------------

/// `OVER (…)` 括号里的内容。
///
/// 三个子句都可选，全空时渲染成 `OVER ()` —— SQL 合法（整表一个窗口），
/// 也是 `ROW_NUMBER() OVER ()` 这种"只要个行号"的常见写法。
#[derive(Clone, Debug, Default)]
pub struct Window {
    pub partition_by: Vec<Expr>,
    pub order_by: Vec<(Expr, crate::stmt::Order)>,
    pub frame: Option<Frame>,
}

impl Window {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn partition_by(mut self, e: Expr) -> Self {
        self.partition_by.push(e);
        self
    }

    pub fn order_by(mut self, e: Expr, o: crate::stmt::Order) -> Self {
        self.order_by.push((e, o));
        self
    }

    /// 累积窗口：`ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW`，做累计和用。
    pub fn rows_cumulative(self) -> Self {
        self.rows_between(FrameBound::UnboundedPreceding, FrameBound::CurrentRow)
    }

    pub fn rows_between(mut self, start: FrameBound, end: FrameBound) -> Self {
        self.frame = Some(Frame { start, end });
        self
    }
}
