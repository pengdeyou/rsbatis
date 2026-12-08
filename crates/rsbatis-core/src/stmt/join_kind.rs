// ============================ JOIN ============================

/// 连接类型。
///
/// 只做 Inner / Left / Cross 三种：Right 可以改写成 Left（交换两侧），
/// Full Outer 在 MySQL 上不存在（要模拟成两次 Left + UNION），MVP 阶段宁可不提供，
/// 也不提供一个在某些方言下悄悄降级的版本。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinKind {
    Inner,
    Left,
    Cross,
}

impl JoinKind {
    pub fn as_sql(self) -> &'static str {
        match self {
            JoinKind::Inner => "INNER JOIN",
            JoinKind::Left => "LEFT JOIN",
            JoinKind::Cross => "CROSS JOIN",
        }
    }
}
