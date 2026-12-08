//! `PageData`：服务层的分页结果。

/// 分页结果（Service 层）。
pub struct PageData<E> {
    pub total: u64,
    pub page_no: u64,
    pub page_size: u64,
    pub items: Vec<E>,
}
