//! 跨语言行为一致性测试（Rust 侧）。
//!
//! 条目编号与 `gbatis/BEHAVIOR.md` 一致（B01~B37），测试名统一为
//! `behavior_b<编号>_<描述>`，便于与 Go / PHP / Java / Python 侧逐条对照。
//!
//! 覆盖范围：本文件覆盖 rsbatis 已实现的条目；软删除（B10~B12）、乐观锁（B13）、
//! 查询缓存（B20~B21）、字段加密（B30）、水平分片（B31~B37）rsbatis 尚未提供，
//! 在对照脚本里记为未实现。

use rsbatis::{
    Dialect, Entity, Flatten, FromRow, HasMany, Session, ShardFilter, SortKey, SqliteDriver,
};
use rsbatis_core::EncryptedText;

// ---------- 测试实体 ----------

#[derive(Entity, FromRow, Debug, Clone)]
struct BUser {
    // None → 不进 INSERT，交给 AUTOINCREMENT
    #[rsbatis(primary_key)]
    id: Option<i64>,
    name: String,
    email: Option<String>,
    age: Option<i32>,
}

#[derive(Entity, FromRow, Debug, Clone)]
struct BDept {
    #[rsbatis(primary_key)]
    id: i64,
    name: String,
}

#[derive(Entity, FromRow, Debug, Clone)]
struct BPost {
    // None → 不进 INSERT，交给 AUTOINCREMENT
    #[rsbatis(primary_key)]
    id: Option<i64>,
    user_id: i64,
    title: String,
}

/// 无 `table` 属性：表名按结构体名 snake_case 推导。
#[derive(Entity, FromRow, Debug, Clone)]
struct BPlain {
    #[rsbatis(primary_key)]
    id: i64,
    label: String,
}

/// 雪花主键。
#[derive(Entity, FromRow, Debug, Clone)]
struct BSnow {
    #[rsbatis(primary_key, snowflake)]
    id: i64,
    name: String,
}

/// 复合主键。
#[derive(Entity, FromRow, Debug, Clone)]
struct BComposite {
    #[rsbatis(primary_key)]
    a: i64,
    #[rsbatis(primary_key)]
    b: i64,
    v: String,
}

/// 内存库 + 建表。
fn new_db() -> Session<SqliteDriver> {
    let mut db = Session::new(SqliteDriver::open_in_memory().expect("打开 SQLite 失败"));
    db.driver_mut()
        .execute_batch(
            "CREATE TABLE b_user (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, email TEXT, age INTEGER);
             CREATE TABLE b_dept (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
             CREATE TABLE b_post (id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL, title TEXT NOT NULL);
             CREATE TABLE b_plain (id INTEGER PRIMARY KEY, label TEXT NOT NULL);
             CREATE TABLE b_snow (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
             CREATE TABLE b_composite (a INTEGER NOT NULL, b INTEGER NOT NULL, v TEXT NOT NULL, PRIMARY KEY (a, b));",
        )
        .expect("建表失败");
    db
}

// ---------- B01 / B02 表名与列名推导 ----------

#[test]
fn behavior_b01_table_name_derivation() {
    // 显式表名优先
    assert_eq!(BUser::TABLE, "b_user");
    // 未声明时按结构体名 snake_case 推导（rsbatis 不做复数化）
    assert_eq!(BPlain::TABLE, "b_plain");
}

#[test]
fn behavior_b02_column_name_derivation() {
    // 字段名映射为同名列
    assert!(BUser::COLUMNS.contains(&"name"));
    assert!(BUser::COLUMNS.contains(&"email"));
    assert!(BUser::COLUMNS.contains(&"age"));
    assert_eq!(BUser::COLUMNS.len(), 4);
}

// ---------- B04 主键 ----------

#[test]
fn behavior_b04_primary_key() {
    // 复合主键：两个字段都是主键
    assert_eq!(BComposite::COLUMNS.len(), 3);
    let mut db = new_db();
    db.insert(&BComposite {
        a: 1,
        b: 2,
        v: "甲".into(),
    })
    .expect("插入复合主键失败");
    let rows: Vec<BComposite> = db
        .all(rsbatis::select! { BComposite })
        .expect("查复合主键失败");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].v, "甲");
}

// ---------- B05 自增主键回填 ----------

#[test]
fn behavior_b05_auto_increment_backfill() {
    let mut db = new_db();
    let user = BUser {
        id: None,
        name: "张三".into(),
        email: None,
        age: Some(20),
    };
    let id = db.insert(&user).expect("插入失败");
    assert!(id > 0, "自增主键应回填：{}", id);
    let users: Vec<BUser> = db.all(rsbatis::select! { BUser }).expect("查询失败");
    assert_eq!(users[0].id, Some(id), "自增主键应回填到实体");
}

// ---------- B06 非自增主键（雪花） ----------

#[test]
fn behavior_b06_application_generated_key() {
    let mut db = new_db();
    let id = db
        .insert(&BSnow {
            id: 0,
            name: "甲".into(),
        })
        .expect("插入雪花主键失败");
    assert!(id > 0, "雪花主键应自动生成：{}", id);
    let second = db
        .insert(&BSnow {
            id: 0,
            name: "乙".into(),
        })
        .expect("插入雪花主键失败");
    assert_ne!(id, second, "雪花主键应互不相同");
}

// ---------- B07 NULL 语义 ----------

#[test]
fn behavior_b07_null_semantics() {
    let mut db = new_db();
    db.insert(&BUser {
        id: None,
        name: "无邮箱".into(),
        email: None,
        age: Some(20),
    })
    .expect("插入失败");
    let users: Vec<BUser> = db.all(rsbatis::select! { BUser }).expect("查询失败");
    assert_eq!(users.len(), 1);
    assert!(users[0].email.is_none(), "NULL 应读成 None");
    assert_eq!(users[0].age, Some(20));
    assert_eq!(users[0].name, "无邮箱");
}

// ---------- B08 忽略字段 ----------

#[derive(Entity, FromRow, Debug, Clone)]
struct BWithIgnored {
    #[rsbatis(primary_key)]
    id: Option<i64>,
    name: String,
    // 非列字段：不参与映射（不建列、不读写）
    #[rsbatis(ignore)]
    scratch: String,
}

#[test]
fn behavior_b08_ignored_field() {
    // 被忽略的字段不进 COLUMNS
    assert_eq!(BWithIgnored::COLUMNS.len(), 2);
    assert!(BWithIgnored::COLUMNS.contains(&"id"));
    assert!(BWithIgnored::COLUMNS.contains(&"name"));
    assert!(!BWithIgnored::COLUMNS.contains(&"scratch"));

    let mut db = new_db();
    db.driver_mut()
        .execute_batch("CREATE TABLE b_with_ignored (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL);")
        .expect("建表失败");
    db.insert(&BWithIgnored {
        id: None,
        name: "甲".into(),
        scratch: "临时".into(),
    })
    .expect("插入失败");
    let rows: Vec<BWithIgnored> = db.all(rsbatis::select! { BWithIgnored }).expect("查询失败");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "甲");
    assert_eq!(rows[0].scratch, "", "被忽略的字段回填成默认值，不参与映射");
}

// ---------- B10~B12 软删除 ----------

#[derive(Entity, FromRow, Debug, Clone)]
struct BSoft {
    #[rsbatis(primary_key)]
    id: Option<i64>,
    name: String,
    // 逻辑删除列：0 = 未删除，1 = 已删除
    #[rsbatis(soft_delete)]
    deleted: i64,
}

#[test]
fn behavior_b10_soft_delete_marker() {
    assert_eq!(
        BSoft::SOFT_DELETE_COLUMN,
        Some("deleted"),
        "软删除列应登记到实体元信息"
    );
}

#[test]
fn behavior_b11_soft_delete_query_and_delete() {
    let mut db = new_db();
    db.driver_mut()
        .execute_batch("CREATE TABLE b_soft (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, deleted INTEGER NOT NULL DEFAULT 0);")
        .expect("建表失败");
    for name in ["甲", "乙"] {
        db.insert(&BSoft {
            id: None,
            name: name.into(),
            deleted: 0,
        })
        .expect("插入失败");
    }

    // 删除 = UPDATE deleted = 1（不是物理删除）
    let affected = db
        .execute(
            rsbatis::delete::<BSoft>()
                .filter(BSoft::name().eq("甲"))
                .build(Dialect::Sqlite),
        )
        .expect("逻辑删除失败");
    assert_eq!(affected, 1);

    // 查询自动只返回未删除的行
    let alive: Vec<BSoft> = db.all(rsbatis::select! { BSoft }).expect("查询失败");
    assert_eq!(alive.len(), 1, "已删除的行不应出现在查询结果里");
    assert_eq!(alive[0].name, "乙");

    // 物理删除是单独的 API
    let affected = db
        .execute(
            rsbatis::delete_hard::<BSoft>()
                .filter(BSoft::name().eq("甲"))
                .build(Dialect::Sqlite),
        )
        .expect("物理删除失败");
    assert_eq!(affected, 1);
}

#[test]
fn behavior_b12_restore() {
    let mut db = new_db();
    db.driver_mut()
        .execute_batch("CREATE TABLE b_soft (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, deleted INTEGER NOT NULL DEFAULT 0);")
        .expect("建表失败");
    db.insert(&BSoft {
        id: None,
        name: "甲".into(),
        deleted: 0,
    })
    .expect("插入失败");
    db.execute(
        rsbatis::delete::<BSoft>()
            .filter(BSoft::name().eq("甲"))
            .build(Dialect::Sqlite),
    )
    .expect("逻辑删除失败");
    assert_eq!(
        db.all::<BSoft>(rsbatis::select! { BSoft }).unwrap().len(),
        0
    );

    // 恢复：把逻辑删除列置回未删除值
    db.execute(
        rsbatis::restore::<BSoft>()
            .filter(BSoft::name().eq("甲"))
            .build(Dialect::Sqlite),
    )
    .expect("恢复失败");
    let alive: Vec<BSoft> = db.all(rsbatis::select! { BSoft }).expect("查询失败");
    assert_eq!(alive.len(), 1, "恢复后应能查到");
    assert_eq!(alive[0].deleted, 0);
}

// ---------- B09 自动时间戳 ----------

#[derive(Entity, FromRow, Debug, Clone)]
struct BStamped {
    #[rsbatis(primary_key)]
    id: Option<i64>,
    name: String,
    #[rsbatis(auto_create_time)]
    created_at: chrono::NaiveDateTime,
    #[rsbatis(auto_update_time)]
    updated_at: chrono::NaiveDateTime,
}

#[test]
fn behavior_b09_auto_timestamp() {
    let mut db = new_db();
    db.driver_mut()
        .execute_batch("CREATE TABLE b_stamped (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, created_at TEXT, updated_at TEXT);")
        .expect("建表失败");

    // 零值 → 填当前时间
    let zero = chrono::NaiveDateTime::default();
    db.insert(&BStamped {
        id: None,
        name: "甲".into(),
        created_at: zero,
        updated_at: zero,
    })
    .expect("插入失败");

    let rows = db
        .fetch(rsbatis::select! { BStamped }.build(Dialect::Sqlite))
        .expect("查询失败");
    assert_eq!(rows.len(), 1);
    let created = rows[0]
        .get_by_name::<String>("created_at")
        .expect("取列失败");
    assert!(
        !created.starts_with("1970-01-01"),
        "自动时间戳应填当前时间，实际={}",
        created
    );

    // 显式设置的值不被覆盖
    let explicit = chrono::DateTime::from_timestamp(1_600_000_000, 0)
        .expect("构造时间")
        .naive_utc();
    db.insert(&BStamped {
        id: None,
        name: "乙".into(),
        created_at: explicit,
        updated_at: explicit,
    })
    .expect("插入失败");
    let rows = db
        .fetch(rsbatis::select! { BStamped }.build(Dialect::Sqlite))
        .expect("查询失败");
    let created = rows[1]
        .get_by_name::<String>("created_at")
        .expect("取列失败");
    assert!(
        created.starts_with("2020-09-13"),
        "显式设置的时间戳不应被覆盖，实际={}",
        created
    );
}

// ---------- B14 唯一索引与零值 ----------

#[derive(Entity, FromRow, Debug, Clone)]
struct BUnique {
    #[rsbatis(primary_key)]
    id: Option<i64>,
    name: String,
    // 唯一索引列：零值必须写 NULL，否则多条记录互相冲突
    // （列可空：写进去的是 NULL，读回来自然是 None）
    #[rsbatis(unique)]
    code: Option<i64>,
}

#[test]
fn behavior_b14_unique_zero_value_writes_null() {
    let mut db = new_db();
    db.driver_mut()
        .execute_batch("CREATE TABLE b_unique (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, code INTEGER UNIQUE);")
        .expect("建表失败");
    // 两条 code 都是 0：唯一约束下必须靠 NULL 才不冲突
    db.insert(&BUnique {
        id: None,
        name: "甲".into(),
        code: Some(0),
    })
    .expect("插入失败");
    db.insert(&BUnique {
        id: None,
        name: "乙".into(),
        code: Some(0),
    })
    .expect("插入失败（唯一列的零值应写 NULL）");

    let rows: Vec<BUnique> = db.all(rsbatis::select! { BUnique }).expect("查询失败");
    assert_eq!(rows.len(), 2, "两条记录都应写入");
}

// ---------- B13 乐观锁 ----------

#[derive(Entity, FromRow, Debug, Clone)]
struct BVersioned {
    #[rsbatis(primary_key)]
    id: Option<i64>,
    name: String,
    // 乐观锁版本列
    #[rsbatis(version)]
    version: i64,
}

#[test]
fn behavior_b13_optimistic_lock() {
    assert_eq!(BVersioned::VERSION_COLUMN, Some("version"));
    let mut db = new_db();
    db.driver_mut()
        .execute_batch("CREATE TABLE b_versioned (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, version INTEGER NOT NULL DEFAULT 0);")
        .expect("建表失败");
    db.insert(&BVersioned {
        id: None,
        name: "甲".into(),
        version: 0,
    })
    .expect("插入失败");

    // 版本匹配 → 更新成功，版本 +1
    let affected = db
        .execute(
            rsbatis::update::<BVersioned>()
                .set(BVersioned::name(), "乙")
                .version("version", 0)
                .build(Dialect::Sqlite),
        )
        .expect("更新失败");
    assert_eq!(affected, 1, "版本匹配时应更新成功");
    let rows: Vec<BVersioned> = db.all(rsbatis::select! { BVersioned }).expect("查询失败");
    assert_eq!(rows[0].name, "乙");
    assert_eq!(rows[0].version, 1, "版本应自增");

    // 版本不匹配 → 影响行数 0（不是报错）
    let affected = db
        .execute(
            rsbatis::update::<BVersioned>()
                .set(BVersioned::name(), "丙")
                .version("version", 0)
                .build(Dialect::Sqlite),
        )
        .expect("更新失败（版本不匹配不应报错）");
    assert_eq!(affected, 0, "版本不匹配时影响行数应为 0");
    let rows: Vec<BVersioned> = db.all(rsbatis::select! { BVersioned }).expect("查询失败");
    assert_eq!(rows[0].name, "乙", "版本不匹配时不应改动数据");
}

// ---------- B20 / B21 查询缓存 ----------

#[test]
fn behavior_b20_cache_key_contains_table_entity_and_params() {
    use rsbatis::QueryCache;
    let params = vec![rsbatis_core::Value::I64(1)];
    let key = QueryCache::key(
        "t_user",
        "my::User",
        "SELECT * FROM t_user WHERE id = ?",
        &params,
    );
    assert!(key.contains("t_user"), "键里必须有表名：{}", key);
    assert!(key.contains("my::User"), "键里必须有实体类型：{}", key);
    assert!(key.contains("SELECT"), "键里必须有 SQL 文本：{}", key);
    assert!(key.contains('1'), "键里必须有参数值：{}", key);

    // 不同实体类型 → 不同键（同一张表不能串数据）
    let other = QueryCache::key(
        "t_user",
        "my::Other",
        "SELECT * FROM t_user WHERE id = ?",
        &params,
    );
    assert_ne!(key, other, "实体类型不同，键必须不同");
    // 不同参数 → 不同键
    let params2 = vec![rsbatis_core::Value::I64(2)];
    let key2 = QueryCache::key(
        "t_user",
        "my::User",
        "SELECT * FROM t_user WHERE id = ?",
        &params2,
    );
    assert_ne!(key, key2, "参数不同，键必须不同");
}

#[test]
fn behavior_b21_write_invalidates_table_cache() {
    use rsbatis::QueryCache;
    let cache = std::sync::Arc::new(QueryCache::new(true));
    let mut db = Session::new(SqliteDriver::open_in_memory().unwrap()).with_cache(cache.clone());
    db.driver_mut()
        .execute_batch(
            "CREATE TABLE b_user (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, email TEXT, age INTEGER);",
        )
        .expect("建表失败");

    // 第一次查：走库
    let first: Vec<BUser> = db.all(rsbatis::select! { BUser }).expect("查询失败");
    assert!(first.is_empty());
    let (_hits, misses) = cache.stats();
    assert_eq!(misses, 1, "首次查询未命中");

    // 第二次查：命中缓存
    let _: Vec<BUser> = db.all(rsbatis::select! { BUser }).expect("查询失败");
    let (hits, _) = cache.stats();
    assert_eq!(hits, 1, "第二次查询应命中缓存");

    // 写入后该表的缓存失效
    db.execute(
        rsbatis::insert::<BUser>()
            .set(BUser::name(), "甲")
            .set_null(BUser::email())
            .set_null(BUser::age())
            .build(Dialect::Sqlite),
    )
    .expect("插入失败");
    let after: Vec<BUser> = db.all(rsbatis::select! { BUser }).expect("查询失败");
    assert_eq!(after.len(), 1, "写入后缓存应失效，重新查库才能看到新数据");
}

// ---------- B30 字段加密 ----------

#[test]
fn behavior_b30_encrypted_field() {
    use rsbatis_core::crypto::{blind_index, decrypt, encrypt, hmac_sha256, sha256, to_hex};

    // SHA-256 与 HMAC-SHA256 的标准向量（不自实现就无从证明实现正确）
    assert_eq!(
        to_hex(&sha256(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        to_hex(&hmac_sha256(
            b"key",
            b"The quick brown fox jumps over the lazy dog"
        )),
        "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8"
    );

    let key = b"k3y-for-behavior-b30";
    // 写入时加密、读取时解密
    let cipher = encrypt(key, b"13800000000");
    assert_ne!(cipher, "13800000000", "落库的应是密文");
    assert_eq!(decrypt(key, &cipher).unwrap(), b"13800000000");

    // 盲索引：确定性（相同明文恒得相同摘要）
    let idx1 = blind_index(key, b"13800000000");
    let idx2 = blind_index(key, b"13800000000");
    assert_eq!(idx1, idx2, "盲索引必须确定性");
    assert_ne!(
        idx1,
        blind_index(b"other-key", b"13800000000"),
        "盲索引必须带密钥"
    );
    assert_ne!(
        idx1,
        blind_index(key, b"13900000000"),
        "不同明文的盲索引必须不同"
    );
}

#[test]
fn behavior_b30_encrypted_column_roundtrip() {
    #[derive(Entity, FromRow, Debug, Clone)]
    #[rsbatis(table = "b_secret")]
    struct Secret {
        #[rsbatis(primary_key)]
        id: Option<i64>,
        /// 密文列：库里存密文
        cipher: EncryptedText,
        /// 盲索引列：等值查询用
        blind: String,
    }

    let key = b"k3y-for-behavior-b30";
    let mut db = new_db();
    db.driver_mut()
        .execute_batch("CREATE TABLE b_secret (id INTEGER PRIMARY KEY AUTOINCREMENT, cipher TEXT NOT NULL, blind TEXT NOT NULL);")
        .expect("建表失败");

    let encrypted = EncryptedText::encrypt(key, "13800000000");
    let blind = rsbatis_core::crypto::blind_index(key, b"13800000000");
    db.insert(&Secret {
        id: None,
        cipher: encrypted,
        blind: blind.clone(),
    })
    .expect("插入失败");

    // 库里存的是密文
    let raw = db
        .fetch(rsbatis::select! { Secret }.build(Dialect::Sqlite))
        .expect("查询失败");
    let stored = raw[0].get_by_name::<String>("cipher").expect("取列失败");
    assert_ne!(stored, "13800000000", "库里应是密文");
    assert_eq!(
        raw[0].get_by_name::<String>("blind").expect("取列失败"),
        blind
    );

    // 按盲索引等值查询能命中（密文本身不能等值查）
    let hit = db
        .fetch(
            rsbatis::select! { Secret }
                .filter(rsbatis_core::Expr::cmp(
                    rsbatis_core::BinOp::Eq,
                    rsbatis_core::Expr::col("b_secret", "blind"),
                    rsbatis_core::Expr::lit(blind),
                ))
                .build(Dialect::Sqlite),
        )
        .expect("按盲索引查询失败");
    assert_eq!(hit.len(), 1, "盲索引等值查询应能命中");
}

// ---------- B31~B37 水平分片 ----------

#[derive(Entity, FromRow, Debug, Clone)]
#[rsbatis(table = "b_shard_user")]
struct BShardUser {
    #[rsbatis(primary_key)]
    id: Option<i64>,
    name: String,
    /// 分片键
    user_id: i64,
}

/// 分片环境：4 个物理分片表。
fn shard_env() -> (
    rsbatis::ShardingSession<rsbatis::TableShards<SqliteDriver>>,
    rsbatis::ShardedTable,
) {
    let mut db = Session::new(SqliteDriver::open_in_memory().expect("打开 SQLite 失败"));
    for name in [
        "b_shard_user_0",
        "b_shard_user_1",
        "b_shard_user_2",
        "b_shard_user_3",
    ] {
        db.driver_mut()
            .execute_batch(&format!(
                "CREATE TABLE {} (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, user_id INTEGER NOT NULL);",
                name
            ))
            .expect("建表失败");
    }
    let table = rsbatis::ShardedTable::new(
        "b_shard_user",
        vec![
            "b_shard_user_0",
            "b_shard_user_1",
            "b_shard_user_2",
            "b_shard_user_3",
        ],
        "user_id",
    );
    let sharding =
        rsbatis::ShardingSession::new(rsbatis::TableShards::new(db), vec![table.clone()]);
    (sharding, table)
}

#[test]
fn behavior_b31_shard_write_routing() {
    let (mut sharding, table) = shard_env();

    // 分片键决定目标物理分片
    for (user_id, name) in [(1i64, "甲"), (2, "乙"), (3, "丙"), (4, "丁")] {
        sharding
            .insert(&BShardUser {
                id: None,
                name: name.into(),
                user_id,
            })
            .expect("写入失败");
    }

    // 每个分片表里都应有数据（4 条 → 4 个分片各 1 条）
    let mut per_shard = 0;
    for i in 0..4u32 {
        let physical = table.physical_table(i);
        let count = sharding
            .backend()
            .session()
            .fetch(
                rsbatis_core::SelectStmt::new(physical)
                    .columns(BShardUser::COLUMNS.to_vec())
                    .build(Dialect::Sqlite),
            )
            .expect("查询失败")
            .len();
        per_shard += count;
    }
    assert_eq!(per_shard, 4, "4 条记录应落到 4 个分片表里");
}

#[test]
fn behavior_b32_shard_query_hit() {
    let (mut sharding, _table) = shard_env();
    for user_id in 1..=8i64 {
        sharding
            .insert(&BShardUser {
                id: None,
                name: format!("n{}", user_id),
                user_id,
            })
            .expect("写入失败");
    }

    // 带分片键：只查命中的分片（user_id=1 → 分片 1，其余分片各 2 条）
    let rows = sharding
        .find::<BShardUser>(&ShardFilter::by_shard_key(rsbatis::Value::I64(1)))
        .expect("查询失败");
    assert_eq!(rows.len(), 2, "只应命中一个分片");

    // 不带分片键 → 广播（全部 8 条）
    let all = sharding
        .find::<BShardUser>(&ShardFilter::broadcast())
        .expect("查询失败");
    assert_eq!(all.len(), 8, "广播应拿到全部分片的数据");
}

#[test]
fn behavior_b33_shard_broadcast_query() {
    let (mut sharding, _table) = shard_env();
    for user_id in 1..=8i64 {
        sharding
            .insert(&BShardUser {
                id: None,
                name: format!("n{}", user_id),
                user_id,
            })
            .expect("写入失败");
    }
    // 不带分片键 → 广播到全部分片，结果按分片顺序依次追加
    let rows = sharding
        .find::<BShardUser>(&ShardFilter::broadcast())
        .expect("广播查询失败");
    assert_eq!(rows.len(), 8, "广播应拿到全部分片的数据");
    let shard_of = |user_id: i64| (user_id % 4) as usize;
    let ids: Vec<i64> = rows.iter().filter_map(|u| u.user_id.into()).collect();
    // 分片序号单调不减 → 结果按分片顺序追加
    let shards: Vec<usize> = ids.iter().map(|id| shard_of(*id)).collect();
    assert!(
        shards.windows(2).all(|w| w[0] <= w[1]),
        "广播结果应按分片顺序追加，实际={:?}",
        shards
    );
}

#[test]
fn behavior_b34_shard_count() {
    let (mut sharding, _table) = shard_env();
    for user_id in 1..=8i64 {
        sharding
            .insert(&BShardUser {
                id: None,
                name: format!("n{}", user_id),
                user_id,
            })
            .expect("写入失败");
    }
    let total = sharding
        .count::<BShardUser>(&ShardFilter::broadcast())
        .expect("计数失败");
    assert_eq!(total, 8, "计数是各分片之和");
}

#[test]
fn behavior_b35_shard_conditional_update_delete() {
    let (mut sharding, _table) = shard_env();
    for user_id in 1..=8i64 {
        sharding
            .insert(&BShardUser {
                id: None,
                name: format!("n{}", user_id),
                user_id,
            })
            .expect("写入失败");
    }
    // 带分片键的条件更新：只作用命中的分片
    let affected = sharding
        .update_where::<BShardUser>(
            vec![("name", rsbatis::Value::Text("改".into()))],
            &ShardFilter::by_shard_key(rsbatis::Value::I64(1)),
        )
        .expect("更新失败");
    assert_eq!(affected, 2, "只应更新命中分片里的 2 条");

    // 广播更新：全部 8 条
    let affected = sharding
        .update_where::<BShardUser>(
            vec![("name", rsbatis::Value::Text("全改".into()))],
            &ShardFilter::broadcast(),
        )
        .expect("更新失败");
    assert_eq!(affected, 8, "广播更新应影响所有分片");

    // 条件删除：带分片键
    let deleted = sharding
        .delete_where::<BShardUser>(&ShardFilter::by_shard_key(rsbatis::Value::I64(1)))
        .expect("删除失败");
    assert_eq!(deleted, 2);
    let left = sharding
        .count::<BShardUser>(&ShardFilter::broadcast())
        .expect("计数失败");
    assert_eq!(left, 6);
}

#[test]
fn behavior_b36_shard_global_sort() {
    let (mut sharding, _table) = shard_env();
    // 让同一个分片里的 id 顺序与全局不一致，才能验证「全局排序」而不是「分片内排序」
    for (id, name) in [(4i64, "d"), (1, "a"), (3, "c"), (2, "b")] {
        sharding
            .insert(&BShardUser {
                id: Some(id),
                name: name.into(),
                user_id: 1,
            })
            .expect("写入失败");
    }
    let sorted = sharding
        .find_sorted::<BShardUser>(
            &ShardFilter::by_shard_key(rsbatis::Value::I64(1)),
            &[SortKey::asc("id")],
        )
        .expect("排序失败");
    let ids: Vec<i64> = sorted.iter().filter_map(|u| u.id).collect();
    assert_eq!(ids, vec![1, 2, 3, 4], "合并后必须全局有序");

    let desc = sharding
        .find_sorted::<BShardUser>(&ShardFilter::broadcast(), &[SortKey::desc("id")])
        .expect("排序失败");
    let ids: Vec<i64> = desc.iter().filter_map(|u| u.id).collect();
    assert_eq!(ids, vec![4, 3, 2, 1], "降序也要全局有序");
}

#[test]
fn behavior_b37_shard_global_paging() {
    let (mut sharding, _table) = shard_env();
    for id in 1..=10i64 {
        sharding
            .insert(&BShardUser {
                id: Some(id),
                name: format!("n{:02}", id),
                user_id: 1,
            })
            .expect("写入失败");
    }
    let page = sharding
        .paginate::<BShardUser>(
            &ShardFilter::broadcast(),
            &[SortKey::asc("id")],
            rsbatis::PageRequest::new(2, 3),
        )
        .expect("分页失败");
    assert_eq!(page.items.len(), 3, "第 2 页应有 3 条");
    assert_eq!(page.total, 10, "总数是全部匹配行数");
    let ids: Vec<i64> = page.items.iter().filter_map(|u| u.id).collect();
    assert_eq!(ids, vec![4, 5, 6], "分页 = 查询 → 全局排序 → 切片");

    // 越界页返回空页，总数不变
    let page = sharding
        .paginate::<BShardUser>(
            &ShardFilter::broadcast(),
            &[SortKey::asc("id")],
            rsbatis::PageRequest::new(99, 3),
        )
        .expect("分页失败");
    assert!(page.items.is_empty(), "越界页应为空");
    assert_eq!(page.total, 10, "越界页总数不变");
}

#[test]
fn behavior_b31_shard_backend_database_level() {
    // 独立库级分片（PHP 口径）：每个分片一个连接 / 一个库，
    // 表名保持逻辑表名 —— 路由与合并语义必须与物理表级一致
    let mut sessions = Vec::new();
    for _ in 0..2 {
        let mut db = Session::new(SqliteDriver::open_in_memory().expect("打开 SQLite 失败"));
        db.driver_mut()
            .execute_batch("CREATE TABLE b_shard_user (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, user_id INTEGER NOT NULL);")
            .expect("建表失败");
        sessions.push(db);
    }
    let table = rsbatis::ShardedTable::new(
        "b_shard_user",
        vec!["b_shard_user_0", "b_shard_user_1"],
        "user_id",
    );
    let mut sharding =
        rsbatis::ShardingSession::new(rsbatis::DatabaseShards::new(sessions), vec![table]);

    for user_id in 1..=4i64 {
        sharding
            .insert(&BShardUser {
                id: None,
                name: format!("n{}", user_id),
                user_id,
            })
            .expect("写入失败");
    }
    // 广播：两个库的数据合并
    let all = sharding
        .find::<BShardUser>(&ShardFilter::broadcast())
        .expect("查询失败");
    assert_eq!(all.len(), 4, "两个库的数据都应被合并");
    // 命中：只查命中的那个库
    let hit = sharding
        .find::<BShardUser>(&ShardFilter::by_shard_key(rsbatis::Value::I64(1)))
        .expect("查询失败");
    assert_eq!(hit.len(), 2, "只应命中一个分片");
    // 计数 = 各分片之和
    let total = sharding
        .count::<BShardUser>(&ShardFilter::broadcast())
        .expect("计数失败");
    assert_eq!(total, 4);
}

// ---------- B15 事务语义 ----------

#[test]
fn behavior_b15_transaction() {
    let mut db = new_db();
    {
        let mut tx = db.transaction().expect("开启事务失败");
        tx.execute(
            rsbatis::insert::<BUser>()
                .set(BUser::name(), "回滚")
                .set_null(BUser::email())
                .set_null(BUser::age())
                .build(Dialect::Sqlite),
        )
        .expect("事务内插入失败");
        tx.rollback().expect("回滚失败");
    }
    let users: Vec<BUser> = db.all(rsbatis::select! { BUser }).expect("查询失败");
    assert!(users.is_empty(), "回滚后不应留下数据");
}

// ---------- B16 批量插入 ----------

#[test]
fn behavior_b16_bulk_insert() {
    let mut db = new_db();
    let models: Vec<BUser> = (1..=3)
        .map(|i| BUser {
            id: None,
            name: format!("n{}", i),
            email: None,
            age: Some(i),
        })
        .collect();
    let affected = db.add_all(&models).expect("批量插入失败");
    assert_eq!(affected, 3, "批量插入应返回受影响行数");
    let users: Vec<BUser> = db.all(rsbatis::select! { BUser }).expect("查询失败");
    assert_eq!(users.len(), 3);
}

// ---------- B17 / B18 批量更新与条件更新删除 ----------

#[test]
fn behavior_b17_bulk_update() {
    let mut db = new_db();
    for i in 1..=2 {
        db.insert(&BUser {
            id: None,
            name: format!("n{}", i),
            email: None,
            age: Some(i),
        })
        .expect("插入失败");
    }
    let affected = db
        .execute(
            rsbatis::update::<BUser>()
                .set(BUser::age(), 99)
                .build(Dialect::Sqlite),
        )
        .expect("批量更新失败");
    assert_eq!(affected, 2, "批量更新应返回受影响行数");
    let users: Vec<BUser> = db.all(rsbatis::select! { BUser }).expect("查询失败");
    assert!(users.iter().all(|u| u.age == Some(99)));
}

#[test]
fn behavior_b18_conditional_update_delete() {
    let mut db = new_db();
    for name in ["甲", "乙", "丙"] {
        db.insert(&BUser {
            id: None,
            name: name.into(),
            email: None,
            age: Some(1),
        })
        .expect("插入失败");
    }
    let affected = db
        .execute(
            rsbatis::update::<BUser>()
                .set(BUser::age(), 50)
                .filter(BUser::name().eq("乙"))
                .build(Dialect::Sqlite),
        )
        .expect("条件更新失败");
    assert_eq!(affected, 1, "条件更新只影响匹配行");

    let affected = db
        .execute(
            rsbatis::delete::<BUser>()
                .filter(BUser::name().eq("甲"))
                .build(Dialect::Sqlite),
        )
        .expect("条件删除失败");
    assert_eq!(affected, 1, "条件删除只影响匹配行");

    let users: Vec<BUser> = db.all(rsbatis::select! { BUser }).expect("查询失败");
    assert_eq!(users.len(), 2);
}

// ---------- B19 分页 ----------

#[test]
fn behavior_b19_pagination() {
    let mut db = new_db();
    for i in 1..=25 {
        db.insert(&BUser {
            id: None,
            name: format!("n{:02}", i),
            email: None,
            age: Some(i),
        })
        .expect("插入失败");
    }
    let stmt = rsbatis::select! { BUser };
    let page: rsbatis::Page<BUser> = db
        .paginate(&stmt, rsbatis::PageRequest::new(2, 10))
        .expect("分页失败");
    assert_eq!(page.items.len(), 10, "当页应有 10 条");
    assert_eq!(page.total, 25, "total 是满足条件的总行数");
    assert_eq!(page.pages(), 3);
    assert!(page.has_next());
}

// ---------- B22 表达式语义 ----------

#[test]
fn behavior_b22_expression_semantics() {
    let mut db = new_db();
    for (name, age) in [("甲", 10), ("乙", 20), ("丙", 30)] {
        db.insert(&BUser {
            id: None,
            name: name.into(),
            email: None,
            age: Some(age),
        })
        .expect("插入失败");
    }
    let mut names = |stmt: rsbatis::Sql| -> Vec<String> {
        db.all::<BUser>(stmt)
            .expect("查询失败")
            .into_iter()
            .map(|u| u.name)
            .collect()
    };

    let mut stmt = rsbatis::select! { BUser };
    stmt = stmt.filter(BUser::age().gt(15));
    let mut got = names(stmt.build(Dialect::Sqlite));
    got.sort();
    let mut want = vec!["乙".to_string(), "丙".to_string()];
    want.sort();
    assert_eq!(got, want);

    let mut stmt = rsbatis::select! { BUser };
    stmt = stmt.filter(BUser::age().between(10, 20));
    let mut got = names(stmt.build(Dialect::Sqlite));
    got.sort();
    let mut want = vec!["乙".to_string(), "甲".to_string()];
    want.sort();
    assert_eq!(got, want);

    let mut stmt = rsbatis::select! { BUser };
    stmt = stmt.filter(BUser::name().like("甲"));
    let got = names(stmt.build(Dialect::Sqlite));
    assert_eq!(got, vec!["甲".to_string()]);

    let mut stmt = rsbatis::select! { BUser };
    stmt = stmt.filter(BUser::email().is_null());
    assert_eq!(names(stmt.build(Dialect::Sqlite)).len(), 3);
}

// ---------- B23 OR 条件优先级 ----------

#[test]
fn behavior_b23_or_group_precedence() {
    let mut db = new_db();
    for (name, age) in [("甲", 10), ("乙", 20), ("丙", 30)] {
        db.insert(&BUser {
            id: None,
            name: name.into(),
            email: None,
            age: Some(age),
        })
        .expect("插入失败");
    }
    // (age = 10 AND name = 甲) OR age = 30
    let mut stmt = rsbatis::select! { BUser };
    stmt = stmt.filter(rsbatis::Expr::or(vec![
        rsbatis::Expr::and(vec![BUser::age().eq(10), BUser::name().eq("甲")]),
        BUser::age().eq(30),
    ]));
    let mut got: Vec<String> = db
        .all::<BUser>(stmt.build(Dialect::Sqlite))
        .expect("查询失败")
        .into_iter()
        .map(|u| u.name)
        .collect();
    got.sort();
    let mut want = vec!["丙".to_string(), "甲".to_string()];
    want.sort();
    assert_eq!(got, want);
}

// ---------- B24 占位符风格 ----------

#[test]
fn behavior_b24_placeholder_style() {
    assert_eq!(Dialect::Sqlite.placeholder(1), "?");
    assert_eq!(Dialect::MySql.placeholder(1), "?");
    assert_eq!(Dialect::Postgres.placeholder(1), "$1");
    assert_eq!(Dialect::Postgres.placeholder(2), "$2");
}

// ---------- B25 类型转换 ----------

#[test]
fn behavior_b25_type_conversion() {
    let mut db = new_db();
    db.driver_mut()
        .execute_batch("INSERT INTO b_user (id, name, email, age) VALUES (1, '甲', NULL, '123');")
        .expect("插入失败");
    let users: Vec<BUser> = db.all(rsbatis::select! { BUser }).expect("查询失败");
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].age, Some(123), "字符串数字应转成整数类型");
}

// ---------- B26 未命中 ----------

#[test]
fn behavior_b26_not_found() {
    let mut db = new_db();
    let one: Option<BUser> = db.one(rsbatis::select! { BUser }).expect("查询失败");
    assert!(one.is_none(), "未命中应返回 None 而不是报错");
}

// ---------- B27 列名大小写 ----------

#[test]
fn behavior_b27_column_name_case_sensitive() {
    let mut db = new_db();
    db.insert(&BUser {
        id: None,
        name: "甲".into(),
        email: None,
        age: Some(1),
    })
    .expect("插入失败");
    let rows = db
        .fetch(rsbatis::select! { BUser }.build(Dialect::Sqlite))
        .expect("查询失败");
    let row = &rows[0];
    // 按列名取值：精确名命中
    assert_eq!(row.get_by_name::<String>("name").expect("取列失败"), "甲");
    // 大小写不同取不到
    assert!(row.index_of("NAME").is_none(), "列名匹配大小写敏感");
}

// ---------- B28 关联预加载 ----------

fn posts_of() -> HasMany<BPost> {
    HasMany::new(BPost::user_id(), |p: &BPost| p.user_id)
}

#[test]
fn behavior_b28_relation_preload() {
    let mut db = new_db();
    let user = BUser {
        id: None,
        name: "张三".into(),
        email: None,
        age: Some(1),
    };
    let uid = db.insert(&user).expect("插入失败");
    db.insert(&BPost {
        id: None,
        user_id: uid,
        title: "第一篇".into(),
    })
    .expect("插入文章失败");

    let users: Vec<BUser> = db.all(rsbatis::select! { BUser }).expect("查父失败");
    let posts = db
        .has_many(&posts_of(), &users, |u| u.id.unwrap_or_default())
        .expect("预加载子失败");
    assert_eq!(posts.len(), 1);
    assert_eq!(posts[0].len(), 1, "关联的子行应被预加载");
    assert_eq!(posts[0][0].title, "第一篇");
}

// ---------- B29 关联赋值写外键 ----------

#[test]
fn behavior_b29_relation_writes_foreign_key() {
    let mut db = new_db();
    let uid = db
        .insert(&BUser {
            id: None,
            name: "余华".into(),
            email: None,
            age: Some(1),
        })
        .expect("插入失败");
    let pid = db
        .insert(&BPost {
            id: None,
            user_id: uid,
            title: "活着".into(),
        })
        .expect("插入文章失败");
    let posts: Vec<BPost> = db.all(rsbatis::select! { BPost }).expect("查询失败");
    assert_eq!(posts.len(), 1);
    assert_eq!(posts[0].id, Some(pid));
    assert_eq!(posts[0].user_id, uid, "关联的外键应被写入");
}

// ---------- B03 嵌入结构体摊平 ----------

/// 可嵌入的值对象（B03）：字段摊平到宿主表。
#[derive(Flatten, Debug, Clone, Default)]
struct BEmbedBase {
    #[rsbatis(column = "tenant_id")]
    tenant_id: Option<i64>,
    #[rsbatis(column = "title")]
    title: String,
}

/// 宿主实体：base 的字段摊平到 b_embedded_order 表。
#[derive(Entity, FromRow, Debug, Clone)]
struct BEmbeddedOrder {
    #[rsbatis(primary_key)]
    id: Option<i64>,
    #[rsbatis(embedded)]
    base: BEmbedBase,
}

#[test]
fn behavior_b03_embedded_flatten() {
    // 嵌入结构体的列元数据（B03）
    assert_eq!(BEmbedBase::FLAT_COLUMNS, ["tenant_id", "title"]);
    assert_eq!(BEmbedBase::FLAT_NULLABLE, ["tenant_id"]);

    let mut db = Session::new(SqliteDriver::open_in_memory().expect("打开 SQLite 失败"));
    db.driver_mut()
        .execute_batch(
            "CREATE TABLE b_embedded_order (\
             id INTEGER PRIMARY KEY AUTOINCREMENT, \
             tenant_id INTEGER, \
             title TEXT NOT NULL);",
        )
        .expect("建表失败");

    let order = BEmbeddedOrder {
        id: None,
        base: BEmbedBase {
            tenant_id: Some(7),
            title: "Hello".into(),
        },
    };
    let id = db.insert(&order).expect("插入嵌入实体失败");
    assert!(id > 0);

    let rows: Vec<BEmbeddedOrder> = db
        .all(rsbatis::select! { BEmbeddedOrder })
        .expect("查询嵌入实体失败");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].base.tenant_id, Some(7), "摊平列 tenant_id 应读回");
    assert_eq!(rows[0].base.title, "Hello", "摊平列 title 应读回");
}

#[test]
fn behavior_b03_embedded_nullable_and_plain_unaffected() {
    // 可空嵌入字段为 None 时不写该列（落库为 NULL），读回仍为 None
    let mut db = Session::new(SqliteDriver::open_in_memory().expect("打开 SQLite 失败"));
    db.driver_mut()
        .execute_batch(
            "CREATE TABLE b_embedded_order (\
             id INTEGER PRIMARY KEY AUTOINCREMENT, \
             tenant_id INTEGER, \
             title TEXT NOT NULL);",
        )
        .expect("建表失败");
    db.insert(&BEmbeddedOrder {
        id: None,
        base: BEmbedBase {
            tenant_id: None,
            title: "NoTenant".into(),
        },
    })
    .expect("插入失败");
    let rows: Vec<BEmbeddedOrder> = db
        .all(rsbatis::select! { BEmbeddedOrder })
        .expect("查询失败");
    assert_eq!(rows[0].base.tenant_id, None);
    assert_eq!(rows[0].base.title, "NoTenant");

    // 无 embedded 字段的普通实体：COLUMNS 不含嵌入列（回归保护）
    assert_eq!(BUser::COLUMNS, &["id", "name", "email", "age"]);
}
