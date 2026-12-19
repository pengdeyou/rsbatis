//! rsbatis-core —— SQLAlchemy Core 的 Rust 等价层。
//!
//! 只做三件事：构造 `Expr`、渲染成 SQL、收集参数。**不**依赖任何数据库驱动，
//! 因此可以单独发布、单独测试、单独被别的项目复用。
//!
//! # 用法
//!
//! ```
//! use rsbatis_core::{select, Column, Dialect, Entity, Expr};
//!
//! struct User;
//! impl Entity for User {
//!     const TABLE: &'static str = "user";
//!     const COLUMNS: &'static [&'static str] = &["id", "name", "age"];
//! }
//!
//! let age = Column::<i32>::new(User::TABLE, "age");
//! let name = Column::<String>::new(User::TABLE, "name");
//!
//! let sql = select::<User>()
//!     .filter(Expr::and(vec![age.ge(18), name.like("zhang%")]))
//!     .build(Dialect::Sqlite);
//!
//! assert_eq!(sql.text, r#"SELECT * FROM "user" WHERE "age" >= ? AND "name" LIKE ?"#);
//! assert_eq!(sql.params.len(), 2);
//! ```
//!
//! # 当前版本状态（0.1.0-alpha.3）
//!
//! 已实现：比较 / AND / OR / NOT / 括号保留 / LIKE / IS NULL / IN / BETWEEN /
//! 算术 / 函数 / CASE / CAST / 别名 / 三方言渲染 / SELECT 的 DISTINCT 与排序分页。
//!
//! 未实现：INSERT / UPDATE / DELETE、JOIN、子查询、CTE、窗口函数、驱动层。

#![forbid(unsafe_code)]

mod column;
pub mod crypto;
mod dialect;
mod expr;
mod id;
mod render;
mod stmt;
mod value;

/// chrono（开启 `chrono` feature 时可用；derive 生成的自动时间戳代码引用它）。
#[cfg(feature = "chrono")]
pub use chrono;
pub use column::Column;
pub use crypto::{blind_index, decrypt, encrypt, hmac_sha256, sha256, EncryptedText};
pub use dialect::Dialect;
pub use expr::{ArithOp, BinOp, Expr, Frame, FrameBound, Window};
pub use id::{IdError, Snowflake};
pub use render::render_expr;
pub use stmt::{
    ConflictSet, DeleteStmt, InsertStmt, Join, JoinKind, Order, SelectStmt, SortOrder, Sql,
    UnionKind, UpdateStmt,
};
pub use value::{IntoValue, Value};

/// 实体元数据。真实实现里由 `#[derive(Entity)]` 生成。
///
/// `COLUMNS` 是"可用列"的唯一权威来源：迁移 diff、文档生成、`IN` 校验、
/// 以及 IDE 补全都靠它（编译器没法把它的值打进错误信息里，见 E4 报告）。
pub trait Entity {
    const TABLE: &'static str;
    /// 表的全部列名，顺序与结构体字段声明顺序一致。
    const COLUMNS: &'static [&'static str] = &[];
    /// 可空列（对应 `Option<T>` 字段）。`#[derive(Entity)]` 自动生成，
    /// 迁移工具和 `FromRow` 用它判断某列是否允许 NULL。
    const NULLABLE: &'static [&'static str] = &[];

    /// 乐观锁版本列（行为规范 B13）。默认 `None`（实体没有乐观锁）。
    ///
    /// 由字段上的 `#[rsbatis(version)]` 声明：更新时该列 `+1`，
    /// 且 WHERE 带 `版本 = 原值`；版本不匹配时影响行数为 0。
    const VERSION_COLUMN: Option<&'static str> = None;

    /// 自动创建时间列（行为规范 B09）。默认 `None`。
    const AUTO_CREATE_TIME_COLUMN: Option<&'static str> = None;

    /// 自动更新时间列（行为规范 B09）。默认 `None`。
    const AUTO_UPDATE_TIME_COLUMN: Option<&'static str> = None;

    /// 逻辑删除的「已删除」值（行为规范 B10）。默认 1。
    const SOFT_DELETE_DELETED: i64 = 1;

    /// 逻辑删除的「未删除」值（行为规范 B10）。默认 0。
    const SOFT_DELETE_ALIVE: i64 = 0;

    /// 逻辑删除列（行为规范 B10~B12）。默认 `None`（实体没有逻辑删除）。
    ///
    /// 由字段上的 `#[rsbatis(soft_delete)]` 声明：该列的 0 表示未删除、1 表示已删除。
    /// 声明后所有查询自动追加 `列 = 0`，删除操作转为 `UPDATE 列 = 1`。
    const SOFT_DELETE_COLUMN: Option<&'static str> = None;

    /// 主键列（复合主键按顺序给出）。由字段上的 `#[rsbatis(primary_key)]` 声明。
    ///
    /// 默认空：没有主键声明的实体仍然可以 `add` / `insert`，只是 `save`（upsert）
    /// 会明确拒绝——"不知道拿哪一列判冲突"时猜一个，等于把数据写错却不报错。
    const PRIMARY_KEY: &'static [&'static str] = &[];

    /// 把模型字段收集成 `(列名, 值)`，供"对象式插入"（`Session::add`）使用。
    ///
    /// 默认实现什么都不做：手写 `impl Entity` 时不需要实现它，
    /// 只是 `add` 会因为没有可写列而拒绝执行（而不是静默插入一行空值）。
    ///
    /// `Option<T>` 字段为 `None` 时**不收集该列**——语义是"这一列交给数据库默认值/可空性"，
    /// 而不是写一个 NULL。显式写 NULL 走 `InsertStmt::set_null`。
    fn column_values(&self, _out: &mut Vec<(&'static str, crate::Value)>) {}

    /// 主键由应用侧生成时返回一个新值；默认 `None`（交给数据库自增或由调用方给值）。
    ///
    /// `#[derive(Entity)]` 在字段标注 `#[rsbatis(primary_key, snowflake)]` 时实现它。
    /// 这里的约定是：**插入时看到主键值为 0 就换成新生成的 id**。0 不是合法的雪花 id
    /// （时间戳部分不可能为 0），所以"0 表示没给"是安全的。
    fn next_id() -> Option<i64> {
        None
    }
}

/// 任何能产出一条 `Sql` 的东西。
///
/// 存在的理由：`Session` 的方法不应该强迫用户先手写 `.build(dialect())`。
/// 有了这个契约，`session.fetch(select! { User where .. })` 可以直接用，
/// 也可以继续传已经 build 好的 `&Sql`（`Sql` 自己也实现了本 trait）。
pub trait ToSql {
    fn to_sql(&self, dialect: Dialect) -> Sql;

    /// 语句写入的表（行为规范 B21：写操作后该表的缓存条目全部失效）。
    ///
    /// 只读语句返回 `None`。默认实现返回 `None`，手写语句类型不受影响。
    fn cache_table(&self) -> Option<&'static str> {
        None
    }

    /// 语句读取的表（行为规范 B20：缓存键里必须带表名）。
    fn select_table(&self) -> Option<&'static str> {
        None
    }
}

impl ToSql for Sql {
    fn to_sql(&self, _dialect: Dialect) -> Sql {
        self.clone()
    }
}

impl<T: ToSql + ?Sized> ToSql for &T {
    fn to_sql(&self, dialect: Dialect) -> Sql {
        (*self).to_sql(dialect)
    }
}

impl ToSql for SelectStmt {
    fn cache_table(&self) -> Option<&'static str> {
        // 读语句不触发失效
        None
    }

    fn select_table(&self) -> Option<&'static str> {
        Some(self.table())
    }

    fn to_sql(&self, dialect: Dialect) -> Sql {
        self.build(dialect)
    }
}

impl ToSql for InsertStmt {
    fn to_sql(&self, dialect: Dialect) -> Sql {
        self.build(dialect)
    }

    fn cache_table(&self) -> Option<&'static str> {
        Some(self.table())
    }
}

impl ToSql for UpdateStmt {
    fn to_sql(&self, dialect: Dialect) -> Sql {
        self.build(dialect)
    }

    fn cache_table(&self) -> Option<&'static str> {
        Some(self.table())
    }
}

impl ToSql for DeleteStmt {
    fn to_sql(&self, dialect: Dialect) -> Sql {
        self.build(dialect)
    }

    fn cache_table(&self) -> Option<&'static str> {
        Some(self.table())
    }
}

/// 开始一个 `SELECT`。表名由实体提供。
pub fn select<T: Entity>() -> SelectStmt {
    SelectStmt::for_entity::<T>()
}

/// 开始一个 `INSERT`。
///
/// 实体声明了自动创建时间列时，构建时若该列未赋值则填当前时间（行为规范 B09）。
pub fn insert<T: Entity>() -> InsertStmt {
    let stmt = InsertStmt::new(T::TABLE);
    match T::AUTO_CREATE_TIME_COLUMN {
        Some(col) => stmt.auto_create_time(col),
        None => stmt,
    }
}

/// 开始一个 `UPDATE`。
///
/// 实体声明了逻辑删除列时，更新只作用于「未删除」的行（行为规范 B10）。
pub fn update<T: Entity>() -> UpdateStmt {
    let stmt = UpdateStmt::new(T::TABLE);
    match T::SOFT_DELETE_COLUMN {
        Some(col) => stmt
            .soft_delete(col)
            .soft_delete_values(T::SOFT_DELETE_DELETED, T::SOFT_DELETE_ALIVE),
        None => stmt,
    }
}

/// 开始一个 `DELETE`。
///
/// 实体声明了逻辑删除列时，删除转为 `UPDATE 列 = 1`（行为规范 B11）；
/// 需要物理删除请用 [`delete_hard`]。
pub fn delete<T: Entity>() -> DeleteStmt {
    let stmt = DeleteStmt::new(T::TABLE);
    match T::SOFT_DELETE_COLUMN {
        Some(col) => stmt
            .soft_delete(col)
            .soft_delete_values(T::SOFT_DELETE_DELETED, T::SOFT_DELETE_ALIVE),
        None => stmt,
    }
}

/// 物理删除（绕过逻辑删除）。
pub fn delete_hard<T: Entity>() -> DeleteStmt {
    DeleteStmt::new(T::TABLE)
}

/// 恢复逻辑删除的记录（行为规范 B12）：把逻辑删除列置回未删除值。
pub fn restore<T: Entity>() -> UpdateStmt {
    let stmt = UpdateStmt::new(T::TABLE);
    match T::SOFT_DELETE_COLUMN {
        Some(col) => stmt
            .restore(col)
            .soft_delete_values(T::SOFT_DELETE_DELETED, T::SOFT_DELETE_ALIVE),
        None => stmt,
    }
}
