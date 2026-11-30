use super::*;

/// 一个 CTE 定义。
///
/// `recursive` 存在的原因：`WITH RECURSIVE` 是**整个 WITH 子句**上的关键字，
/// 只要有一个递归 CTE，`RECURSIVE` 就得写在 `WITH` 后面（不能写在单个 CTE 上）。
/// 所以这个标记挂在每个 CTE 上，渲染时聚合判断。
#[derive(Clone, Debug)]
pub struct Cte {
    pub name: &'static str,
    pub body: Box<SelectStmt>,
    pub recursive: bool,
}
