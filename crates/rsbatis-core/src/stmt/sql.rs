use super::*;

/// 渲染结果：SQL 文本 + 按出现顺序排列的参数 + 降级说明。
///
/// 参数顺序即占位符顺序，PostgreSQL 的 `$N` 也按这个顺序编号，所以驱动层
/// 只要按顺序 `bind` 即可，不需要再做重排。
#[derive(Clone, Debug)]
pub struct Sql {
    pub text: String,
    pub params: Vec<Value>,
    /// 该方言下无法表达、已被降级的特性说明（正常情况下应为空）。
    pub warnings: Vec<String>,
    /// 语句作用的表（行为规范 B21：写操作后该表的缓存条目全部失效）。
    ///
    /// 由语句构造器填好；`Sql::raw` 这类裸 SQL 没有表信息。
    pub table: Option<&'static str>,
}

impl Sql {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            params: Vec::new(),
            warnings: Vec::new(),
            table: None,
        }
    }

    /// 直接包裹一段 SQL 文本，不经过任何渲染。驱动层的 batch / DDL 用这个。
    pub fn raw(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            params: Vec::new(),
            warnings: Vec::new(),
            table: None,
        }
    }

    pub fn has_warning(&self) -> bool {
        !self.warnings.is_empty()
    }
}

impl Default for Sql {
    fn default() -> Self {
        Self::new()
    }
}
