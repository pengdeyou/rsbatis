//! 密码哈希：PBKDF2-HMAC-SHA256 + 随机盐，落库格式 `salt$hash`。
//!
//! 与 Python 版 `common/security.py` 同算法、同迭代次数、同存储格式：
//! 同一个账号在两边可以互相校验（迁移期常用）。

use pbkdf2::pbkdf2_hmac;
use rand::Rng;
use sha2::Sha256;

const ITERATIONS: u32 = 120_000;

/// 返回 `salt$hash`，盐 16 字节（32 位十六进制）。
pub fn hash_password(raw: &str) -> String {
    let mut salt = [0u8; 16];
    rand::thread_rng().fill(&mut salt);
    let salt_hex = hex(&salt);

    let mut out = [0u8; 32];
    pbkdf2_hmac::<Sha256>(raw.as_bytes(), salt_hex.as_bytes(), ITERATIONS, &mut out);
    format!("{salt_hex}${}", hex(&out))
}

/// 校验明文与 `salt$hash` 是否匹配。格式不对一律返回 false，不 panic。
pub fn verify_password(raw: &str, hashed: &str) -> bool {
    let Some((salt, expected)) = hashed.split_once('$') else {
        return false;
    };
    let mut out = [0u8; 32];
    pbkdf2_hmac::<Sha256>(raw.as_bytes(), salt.as_bytes(), ITERATIONS, &mut out);
    // 长度不等时直接失败，避免下面逐字节比较越界
    if expected.len() != out.len() * 2 {
        return false;
    }
    ct_eq(hex(&out).as_bytes(), expected.as_bytes())
}

/// 常数时间比较：避免按字节提前返回泄露"前几位对上了"。
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b) {
        diff |= x ^ y;
    }
    diff == 0
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}
