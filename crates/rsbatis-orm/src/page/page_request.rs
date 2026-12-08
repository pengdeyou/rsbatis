use super::*;

/// 分页请求。`page` 从 1 开始（不是 0），`size` 必须大于 0。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageRequest {
    pub page: u64,
    pub size: u64,
}

impl PageRequest {
    pub fn new(page: u64, size: u64) -> Self {
        Self { page, size }
    }

    /// 第一页，每页 `size` 条。
    pub fn first(size: u64) -> Self {
        Self { page: 1, size }
    }

    /// 本页对应的 `OFFSET`，同时校验参数。
    ///
    /// `page = 0` 明确当错误处理而不是当成第一页：静默纠正会让"前端传 0"这种 bug
    /// 一直存在，而且用户看到的永远是第一页，没人会发现。
    pub fn offset(&self) -> Result<u64, DriverError> {
        if self.size == 0 {
            return Err(DriverError::new(
                ErrorKind::Other,
                "分页 size 必须大于 0（size = 0 的 count 查询没有意义）",
            ));
        }
        if self.page == 0 {
            return Err(DriverError::new(
                ErrorKind::Other,
                "分页 page 从 1 开始（page = 0 不是合法页号）",
            ));
        }
        self.page
            .checked_sub(1)
            .and_then(|p| p.checked_mul(self.size))
            .ok_or_else(|| {
                DriverError::new(
                    ErrorKind::OutOfRange,
                    "分页 offset 溢出 u64（page × size 太大）",
                )
            })
    }
}
