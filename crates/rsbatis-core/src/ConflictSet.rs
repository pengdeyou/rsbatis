use super::*;

// ============================ INSERT ============================

/// 冲突时某一列要写入的值。
///
/// 为什么需要这个枚举而不是直接传 `Value`：upsert 最常见的形式是
/// "用这次插入的值覆盖"，而那个值**此刻还不知道**（它在 `VALUES` 里）——
/// 只能在 SQL 里用方言自己的引用语法表达（SQLite/PG 是 `excluded.col`，
/// MySQL 是 `VALUES(col)`）。把它建模成枚举，就不会出现"把 NULL 当成覆盖值"
/// 这种静默错误。
#[derive(Clone, Debug)]
pub enum ConflictSet {
    /// 用本次插入的值覆盖：`SET c = excluded.c` / `SET c = VALUES(c)`。
    KeepInserted,
    /// 写一个常量值（会额外占一个参数位）。
    Value(Value),
}
