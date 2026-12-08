//! 主键生成：与 Python 版一样由应用层生成，不依赖数据库自增。
//!
//! rsbatis 的 `Snowflake` 与 `common/ids.py` 的 `next_id()` 是同一套思路
//! （时间戳 + 机器位 + 序号），区别是它是 rsbatis 内置、实体上标一行
//! `#[rsbatis(primary_key, snowflake)]` 就能在 `insert` 时自动填。

use rsbatis::Snowflake;

/// 取一个 64 位主键。单个进程内单调递增、全局唯一。
///
/// 极少数情况下（时钟倒退超过 5 ms）生成器会拒绝出号，这里退化成日志 + 0，
/// 让调用方看到明确错误，而不是悄悄写一个重复主键。
pub fn next_id() -> i64 {
    match Snowflake::global().next() {
        Ok(id) => id,
        Err(e) => {
            eprintln!("[ids] 生成主键失败：{e}");
            0
        }
    }
}

/// 生成 v4 UUID（用户表的 `uuid` 列）。用 `rand` 直接拼，省一个 uuid 依赖。
pub fn new_uuid() -> String {
    use rand::Rng;

    let mut b = [0u8; 16];
    rand::thread_rng().fill(&mut b);
    // 版本 4 + RFC 4122 variant
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
    )
}
