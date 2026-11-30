//! 入口：读配置 → 建表（迁移）→ 注册路由 → 起服务。
//!
//! ```bash
//! cargo run --bin rsboot-demo            # 默认 127.0.0.1:8011，SQLite ./rsboot-demo.db
//! HOST=0.0.0.0 PORT=8011 cargo run       # 环境变量覆盖
//! cargo run --bin seed                   # 重建表并灌演示数据（仅开发库）
//! ```
//!
//! Swagger：<http://127.0.0.1:8011/docs>，OpenAPI：`/openapi.json`。

use rsboot::{App, Router};
use rsboot_demo::common::{self, Settings};
use rsboot_demo::controller;

fn main() -> rsboot::Result<()> {
    let settings = Settings::from_env();

    let mut app = App::builder()
        .config(common::app_config(&settings))
        .database("default", settings.db_url.clone())
        // 建表由 migrations/ 下的 SQL 负责：rsboot 在启动阶段聚合并按版本号升序执行，
        // 重复启动不会重复应用（版本记在 rsbatis_migrations 表里）
        .migrate_on_start("migrations")
        .build()?;

    let router = controller::register(Router::new())?;
    println!(
        "{} 监听 http://{}（库：{}）",
        settings.app_name,
        settings.bind(),
        settings.db_url
    );
    app.serve(router)
}
