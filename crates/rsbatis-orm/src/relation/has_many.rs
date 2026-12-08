use super::*;

/// 一对多：父持有一组子，子表里有一列指向父。
pub struct HasMany<C> {
    pub(crate) fk: Column<i64>,
    pub(crate) key_of: fn(&C) -> i64,
    pub(crate) _c: PhantomData<C>,
}

impl<C> HasMany<C> {
    /// `fk` 是**子表**里指向父的那一列；`key_of` 从子实例取出该列的值，用于分组。
    pub fn new(fk: Column<i64>, key_of: fn(&C) -> i64) -> Self {
        Self {
            fk,
            key_of,
            _c: PhantomData,
        }
    }

    pub fn fk(&self) -> Column<i64> {
        self.fk
    }

    /// `EXISTS (SELECT 1 FROM 子表 WHERE 子表.fk = parent_col)` —— 直接当筛选条件用。
    ///
    /// ```ignore
    /// // 有文章的用户
    /// let stmt = select::<User>().filter(Post::user().exists_filter(User::id()));
    /// ```
    ///
    /// `parent_col` 必须是**外层**查询里那张父表的列。外层用了别名时记得
    /// `.of_table("u")` —— 否则渲染出 `users.id` 而 `FROM` 是 `u`，SQLite 直接报
    /// "no such column"，MySQL 会把它当成……不，MySQL 也报错，但报的是
    /// "Unknown column 'users.id' in 'where clause'"，找起来一样费劲。
    pub fn exists_filter(&self, parent_col: Column<i64>) -> Expr {
        Expr::exists(&self.exists_sub(parent_col))
    }

    /// `NOT EXISTS (…)`：没有任何子行的父。
    pub fn not_exists_filter(&self, parent_col: Column<i64>) -> Expr {
        Expr::not(self.exists_filter(parent_col))
    }

    /// 子查询本体。公开出来是为了让调用方能叠加条件（比如"有已发布的文章"）。
    pub fn exists_sub(&self, parent_col: Column<i64>) -> SelectStmt {
        // 用 `fk.base_table()` 而不是某个 `C::TABLE`：`HasMany<C>` 不要求 `C: Entity`，
        // 而描述符已经把子表名带在 fk 上了，两者必须一致（`ManyToMany` 那边专门校验过）。
        SelectStmt::new(self.fk.base_table())
            .column_expr(Expr::lit(1_i64).as_("__exists"))
            .and_filter(Expr::cmp(BinOp::Eq, self.fk.expr(), parent_col.expr()))
    }
}
