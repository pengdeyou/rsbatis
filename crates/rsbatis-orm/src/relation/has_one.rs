use super::*;

/// 多对一：子持有唯一父，子表里有一列指向父。
/// 一对一的描述符。
///
/// 与 `HasMany` 的区别只在返回类型：父侧拿 `Option<C>` 而不是 `Vec<C>`。查询次数据
/// 相同——都是**一条 `IN` 查询**把整批父的子行取回来。SQL 里没法对每个父分别
/// `LIMIT 1`，所以"取第一条"发生在内存里。
///
/// 这条约束必须由使用者保证：**数据本身是唯一的一对一**。如果表里同一个外键值
/// 出现多行，这里返回哪一行取决于数据库的返回顺序，是静默的不确定结果——需要
/// "多条里挑特定一条"的场景请显式用 `select!` 加条件查询，别用这个描述符。
#[derive(Clone, Copy)]
pub struct HasOne<C> {
    pub(crate) fk: Column<i64>,
    pub(crate) key_of: fn(&C) -> i64,
}

impl<C> HasOne<C> {
    pub fn new(fk: Column<i64>, key_of: fn(&C) -> i64) -> Self {
        Self { fk, key_of }
    }

    pub fn fk(&self) -> Column<i64> {
        self.fk
    }
}
