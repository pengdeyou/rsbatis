#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// 违反唯一约束。
    UniqueViolation,
    /// 违反外键约束。
    ForeignKeyViolation,
    /// 其他约束（NOT NULL / CHECK）。
    ConstraintViolation,
    /// SQL 语法或语义错误（多半是我们自己生成的 SQL 有问题）。
    Sql,
    /// 连接不可用、被关闭。
    Connection,
    /// 类型不匹配：读回来的值和期望的 Rust 类型不符。
    TypeMismatch,
    /// 该驱动不支持所请求的能力（例如某些驱动的显式事务）。
    Unsupported,
    /// 数值超出目标类型范围（例如把 `i64` 读进 `i32`）。
    OutOfRange,
    /// 列名 / 下标不存在。
    ColumnNotFound,
    /// 其他未分类错误，含原始消息。
    Other,
}

impl ErrorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorKind::UniqueViolation => "unique violation",
            ErrorKind::ForeignKeyViolation => "foreign key violation",
            ErrorKind::ConstraintViolation => "constraint violation",
            ErrorKind::Sql => "sql error",
            ErrorKind::Connection => "connection error",
            ErrorKind::TypeMismatch => "type mismatch",
            ErrorKind::OutOfRange => "out of range",
            ErrorKind::ColumnNotFound => "column not found",
            ErrorKind::Unsupported => "unsupported by driver",
            ErrorKind::Other => "driver error",
        }
    }
}
