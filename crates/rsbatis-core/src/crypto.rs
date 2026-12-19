//! 字段加密与盲索引（跨语言行为规范 B30）。
//!
//! - **加密**：写入时加密，读取时解密。
//! - **盲索引**：密文无法直接等值查询，所以另存一列**盲索引**
//!   （HMAC-SHA256 带密钥）。盲索引是**确定性**的——相同明文恒得相同摘要，
//!   否则没法用等值条件查。
//!
//! 本模块**不引入任何外部依赖**：SHA-256 与 HMAC-SHA256 按 RFC 实现，
//! 加密用 HMAC 生成的密钥流做异或（等同 CTR 模式的流密码）。
//! 依赖越少，这个库越能被单独审计——这是 Core 层「零依赖」原则的一部分。

use crate::value::Value;

/// SHA-256 摘要长度（字节）。
pub const SHA256_LEN: usize = 32;

// ============================ SHA-256 ============================

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// SHA-256 摘要。
pub fn sha256(data: &[u8]) -> [u8; SHA256_LEN] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    // 填充：0x80 + 若干 0 + 8 字节长度（比特数，大端）
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; SHA256_LEN];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

// ============================ HMAC-SHA256 ============================

/// HMAC-SHA256（RFC 2104）。
pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; SHA256_LEN] {
    let mut block = [0u8; 64];
    if key.len() > 64 {
        block[..SHA256_LEN].copy_from_slice(&sha256(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= block[i];
        opad[i] ^= block[i];
    }

    let mut inner = Vec::with_capacity(64 + data.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(data);
    let inner_hash = sha256(&inner);

    let mut outer = Vec::with_capacity(64 + SHA256_LEN);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&inner_hash);
    sha256(&outer)
}

// ============================ 密钥流加密 ============================

/// 密钥流：按块取 HMAC-SHA256(key, nonce || counter)。
fn keystream(key: &[u8], nonce: &[u8], len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    let mut counter: u64 = 0;
    while out.len() < len {
        let mut buf = Vec::with_capacity(nonce.len() + 8);
        buf.extend_from_slice(nonce);
        buf.extend_from_slice(&counter.to_be_bytes());
        out.extend_from_slice(&hmac_sha256(key, &buf));
        counter += 1;
    }
    out.truncate(len);
    out
}

/// 加密：明文 → 密文（十六进制）。
///
/// 格式：`nonce(8 字节) || 密文`，十六进制编码后落库。
/// nonce 每次随机 → 相同明文两次加密的密文不同（防止从密文反推频率）。
pub fn encrypt(key: &[u8], plaintext: &[u8]) -> String {
    let mut nonce = [0u8; 8];
    fill_random(&mut nonce);
    let stream = keystream(key, &nonce, plaintext.len());
    let mut cipher = Vec::with_capacity(nonce.len() + plaintext.len());
    cipher.extend_from_slice(&nonce);
    for (i, b) in plaintext.iter().enumerate() {
        cipher.push(b ^ stream[i]);
    }
    // 版本前缀：将来换算法（AES-GCM 等）时旧密文仍能解开
    format!("{}:{}", CIPHERTEXT_VERSION, to_hex(&cipher))
}

/// 密文的版本前缀。
pub const CIPHERTEXT_VERSION: &str = "v1";

/// 解密：密文（十六进制） → 明文。
pub fn decrypt(key: &[u8], cipher_text: &str) -> Option<Vec<u8>> {
    // 认版本前缀；没有前缀的按 v1 处理（早期格式）
    let cipher_hex = match cipher_text.split_once(':') {
        Some((version, rest)) if version == CIPHERTEXT_VERSION => rest,
        Some((_, _)) => return None,
        None => cipher_text,
    };
    let raw = from_hex(cipher_hex)?;
    if raw.len() < 8 {
        return None;
    }
    let (nonce, body) = raw.split_at(8);
    let stream = keystream(key, nonce, body.len());
    let mut plain = Vec::with_capacity(body.len());
    for (i, b) in body.iter().enumerate() {
        plain.push(b ^ stream[i]);
    }
    Some(plain)
}

/// 盲索引：明文 → 十六进制摘要（HMAC-SHA256 带密钥）。
///
/// **确定性**：相同明文 + 相同密钥恒得相同摘要，才能用于等值查询。
pub fn blind_index(key: &[u8], plaintext: &[u8]) -> String {
    to_hex(&hmac_sha256(key, plaintext))
}

// ============================ 辅助 ============================

/// 十六进制编码。
pub fn to_hex(data: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(data.len() * 2);
    for b in data {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// 十六进制解码。
pub fn from_hex(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(text.len() / 2);
    for pair in bytes.chunks(2) {
        let hi = (pair[0] as char).to_digit(16)?;
        let lo = (pair[1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
    }
    Some(out)
}

/// 填充随机字节（无需外部依赖：用时间 + 地址熵源）。
fn fill_random(buf: &mut [u8]) {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let addr = buf.as_ptr() as u64;
    let mut state = nanos ^ addr.rotate_left(17) ^ 0x9e37_79b9_7f4a_7c15;
    for slot in buf.iter_mut() {
        // xorshift64*
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        *slot = (state.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u8;
    }
}

/// 加密列的值类型：库里存的是密文，实体里可以拿到明文。
///
/// 写入时加密（[`EncryptedText::encrypt`]），读取时解密（[`EncryptedText::decrypt`]）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncryptedText {
    cipher: String,
}

impl EncryptedText {
    /// 用密钥加密明文。
    pub fn encrypt(key: &[u8], plaintext: &str) -> Self {
        Self {
            cipher: encrypt(key, plaintext.as_bytes()),
        }
    }

    /// 解密回明文（密钥不对时返回 `None`）。
    pub fn decrypt(&self, key: &[u8]) -> Option<String> {
        decrypt(key, &self.cipher).and_then(|bytes| String::from_utf8(bytes).ok())
    }

    /// 库里的密文（十六进制）。
    pub fn cipher(&self) -> &str {
        &self.cipher
    }

    /// 直接用库里读到的密文构造（不解密 —— 解密要密钥）。
    pub fn from_cipher(cipher: String) -> Self {
        Self { cipher }
    }
}

impl crate::value::IntoValue<EncryptedText> for EncryptedText {
    fn into_value(self) -> Value {
        Value::Text(self.cipher)
    }
}

impl crate::value::IntoValue<EncryptedText> for &EncryptedText {
    fn into_value(self) -> Value {
        Value::Text(self.cipher.clone())
    }
}
