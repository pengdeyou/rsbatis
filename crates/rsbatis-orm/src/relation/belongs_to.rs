use super::*;

pub struct BelongsTo<P> {
    pub(crate) fk: Column<i64>,
    /// 父表上被引用的列（通常是主键）。
    ///
    /// 必须有它：预加载时查的是**父表**，过滤条件得用父表的列。
    /// 只拿子表外键去查父表，渲染出来是 `SELECT * FROM parent WHERE child_fk IN (...)`，
    /// 列名在父表里根本不存在——轻则报错，重则撞上同名列表静默查错。
    pub(crate) parent_col: Column<i64>,
    pub(crate) key_of: fn(&P) -> i64,
    pub(crate) _p: PhantomData<P>,
}

impl<P> BelongsTo<P> {
    pub fn new(fk: Column<i64>, parent_col: Column<i64>, key_of: fn(&P) -> i64) -> Self {
        Self {
            fk,
            parent_col,
            key_of,
            _p: PhantomData,
        }
    }

    /// 子表里指向父的列。
    pub fn fk(&self) -> Column<i64> {
        self.fk
    }

    /// 父表里被引用的列。
    pub fn parent_col(&self) -> Column<i64> {
        self.parent_col
    }
}
