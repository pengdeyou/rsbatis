//! 跨语言 SQL 语料对照 · 分片层（Rust 侧）。
//!
//! 语料的 `sharding` 段描述**分片意图**（写入路由 / 命中查询 / 广播 / 计数 /
//! 条件更新删 / 全局排序 / 全局分页），各语言用自己的分片 API 表达，
//! 断言**与路由算法无关**的不变量（取模 / 哈希都能过）。
//!
//! 两种后端都要跑：**物理表级**（Go / Java 口径）与**独立库级**（PHP 口径）——
//! 语义必须一致，差别只在「一句话发到哪个库、哪张表」。

use std::fs;
use std::path::PathBuf;

use rsbatis::{
    Entity, FromRow, Session, ShardFilter, ShardedTable, ShardingSession, SortKey, SqliteDriver,
};
use serde_json::Value as Json;

/// 语料实体（分片表）。
#[derive(Entity, FromRow, Debug, Clone)]
#[rsbatis(table = "t_user")]
struct ShardUser {
    id: Option<i64>,
    name: String,
    user_id: i64,
}

/// 语料文件路径（工作区根下的 sql_corpus/）。
fn corpus_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../sql_corpus/corpus.json")
}

fn load_corpus() -> Json {
    let path = corpus_path();
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("读取语料失败 {}: {}", path.display(), e));
    serde_json::from_str(&text).expect("解析语料失败")
}

/// 分片语料里的种子行。
fn seed_rows(corpus: &Json) -> Vec<(i64, String, i64)> {
    corpus
        .get("sharding")
        .and_then(|s| s.get("rows"))
        .and_then(Json::as_array)
        .map(|rows| {
            rows.iter()
                .map(|r| {
                    (
                        r.get("id").and_then(Json::as_i64).unwrap_or(0),
                        r.get("name")
                            .and_then(Json::as_str)
                            .unwrap_or("")
                            .to_string(),
                        r.get("user_id").and_then(Json::as_i64).unwrap_or(0),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// 分片数。
fn shard_count(corpus: &Json) -> u32 {
    corpus
        .get("sharding")
        .and_then(|s| s.get("shard_count"))
        .and_then(Json::as_u64)
        .unwrap_or(4) as u32
}

/// 建一套分片环境（物理表级：同一库多张表）。
fn table_shards(corpus: &Json) -> ShardingSession<rsbatis::TableShards<SqliteDriver>> {
    let count = shard_count(corpus) as usize;
    let mut db = Session::new(SqliteDriver::open_in_memory().expect("打开 SQLite 失败"));
    let mut names: Vec<&'static str> = Vec::new();
    for i in 0..count {
        let name: &'static str = Box::leak(format!("t_user_{}", i).into_boxed_str());
        names.push(name);
        db.driver_mut()
            .execute_batch(&format!(
                "CREATE TABLE {} (id INTEGER PRIMARY KEY, name TEXT NOT NULL, user_id INTEGER NOT NULL);",
                name
            ))
            .expect("建表失败");
    }
    let table = ShardedTable::new("t_user", names, "user_id");
    ShardingSession::new(rsbatis::TableShards::new(db), vec![table])
}

/// 建一套分片环境（独立库级：一个分片一个连接）。
fn database_shards(corpus: &Json) -> ShardingSession<rsbatis::DatabaseShards<SqliteDriver>> {
    let count = shard_count(corpus) as usize;
    let mut sessions = Vec::new();
    for _ in 0..count {
        let mut db = Session::new(SqliteDriver::open_in_memory().expect("打开 SQLite 失败"));
        db.driver_mut()
            .execute_batch(
                "CREATE TABLE t_user (id INTEGER PRIMARY KEY, name TEXT NOT NULL, user_id INTEGER NOT NULL);",
            )
            .expect("建表失败");
        sessions.push(db);
    }
    let table = ShardedTable::new(
        "t_user",
        (0..count)
            .map(|i| -> &'static str { Box::leak(format!("t_user_{}", i).into_boxed_str()) })
            .collect(),
        "user_id",
    );
    ShardingSession::new(rsbatis::DatabaseShards::new(sessions), vec![table])
}

/// 灌入语料的种子行。
fn seed(sharding: &mut ShardingSession<impl rsbatis::ShardBackend>, rows: &[(i64, String, i64)]) {
    for (id, name, user_id) in rows {
        sharding
            .insert(&ShardUser {
                id: Some(*id),
                name: name.clone(),
                user_id: *user_id,
            })
            .expect("写入失败");
    }
}

/// 跑一遍分片语料（对两种后端各跑一次）。
fn run_corpus() {
    let corpus = load_corpus();
    let rows = seed_rows(&corpus);
    let total = rows.len() as u64;

    // ---- 物理表级 ----
    {
        let mut sharding = table_shards(&corpus);
        // 写入按分片键路由
        seed(&mut sharding, &rows);
        let count = sharding
            .count::<ShardUser>(&ShardFilter::broadcast())
            .expect("计数失败");
        assert_eq!(count, total, "写入后总数应等于种子行数");

        // 命中查询：只返回该分片键的行
        let hit = sharding
            .find::<ShardUser>(&ShardFilter::by_shard_key(rsbatis::Value::I64(1)))
            .expect("查询失败");
        assert_eq!(
            hit.len(),
            rows.iter().filter(|(_, _, k)| *k == 1).count(),
            "命中查询应只返回该分片键的行"
        );

        // 广播查询：全部
        let all = sharding
            .find::<ShardUser>(&ShardFilter::broadcast())
            .expect("查询失败");
        assert_eq!(all.len() as u64, total, "广播应返回全部行");

        // 计数 = 各分片之和
        assert_eq!(
            sharding
                .count::<ShardUser>(&ShardFilter::broadcast())
                .expect("计数失败"),
            total
        );

        // 按分片键更新：只影响该键的行
        let affected = sharding
            .update_where::<ShardUser>(
                vec![("name", rsbatis::Value::Text("改".into()))],
                &ShardFilter::by_shard_key(rsbatis::Value::I64(1)),
            )
            .expect("更新失败");
        assert_eq!(
            affected as u64,
            rows.iter().filter(|(_, _, k)| *k == 1).count() as u64,
            "按键更新只应影响该分片键的行"
        );

        // 全局排序（合并后排序）
        let sorted = sharding
            .find_sorted::<ShardUser>(&ShardFilter::broadcast(), &[SortKey::asc("id")])
            .expect("排序失败");
        let ids: Vec<i64> = sorted.iter().filter_map(|u| u.id).collect();
        assert_eq!(ids, vec![1, 2, 3, 4], "合并后必须全局有序");

        // 全局分页：查询 → 排序 → 切片
        let page = sharding
            .paginate::<ShardUser>(
                &ShardFilter::broadcast(),
                &[SortKey::asc("id")],
                rsbatis::PageRequest::new(2, 2),
            )
            .expect("分页失败");
        assert_eq!(page.total, total, "总数是全部匹配行数");
        assert_eq!(page.items.len(), 2);
        let ids: Vec<i64> = page.items.iter().filter_map(|u| u.id).collect();
        assert_eq!(ids, vec![3, 4], "第 2 页应是第 3、4 条");

        // 广播删除：全部
        let deleted = sharding
            .delete_where::<ShardUser>(&ShardFilter::broadcast())
            .expect("删除失败");
        assert_eq!(deleted as u64, total, "广播删除应删掉全部");
        assert_eq!(
            sharding
                .count::<ShardUser>(&ShardFilter::broadcast())
                .expect("计数失败"),
            0
        );

        // 分片键零值是**合法取值**（按算法路由，不等于「缺少分片键」）
        let zero = sharding.insert(&ShardUser {
            id: None,
            name: "零值".into(),
            user_id: 0,
        });
        assert!(zero.is_ok(), "分片键零值应能正常写入");
    }

    // ---- 独立库级（PHP 口径）：语义必须与物理表级一致 ----
    {
        let mut sharding = database_shards(&corpus);
        seed(&mut sharding, &rows);
        assert_eq!(
            sharding
                .count::<ShardUser>(&ShardFilter::broadcast())
                .expect("计数失败"),
            total
        );
        let hit = sharding
            .find::<ShardUser>(&ShardFilter::by_shard_key(rsbatis::Value::I64(1)))
            .expect("查询失败");
        assert_eq!(
            hit.len(),
            rows.iter().filter(|(_, _, k)| *k == 1).count(),
            "独立库级的命中语义应与物理表级一致"
        );
        let sorted = sharding
            .find_sorted::<ShardUser>(&ShardFilter::broadcast(), &[SortKey::asc("id")])
            .expect("排序失败");
        let ids: Vec<i64> = sorted.iter().filter_map(|u| u.id).collect();
        assert_eq!(ids, vec![1, 2, 3, 4], "独立库级也要全局有序");
    }
}

#[test]
fn sql_corpus_sharding_matches_python() {
    run_corpus();
}
