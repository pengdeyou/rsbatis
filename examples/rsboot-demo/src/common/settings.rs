//! `Settings`：`.env` → 环境变量 → 默认值，映射成 rsboot 的 `app.env` / `http.*`。
//!
//! rsboot 自己有一套 `app.env` / `http.bind` 的配置分层（YAML / ini / env），
//! 这里只负责把示例项目的 `APP_NAME` / `HOST` / `PORT` / `DB_URL` 翻译成
//! rsboot 认识的键，让两边的启动方式一致。

use rsboot::Config;

/// 示例项目的运行参数。
#[derive(Debug, Clone)]
pub struct Settings {
    pub app_name: String,
    pub host: String,
    pub port: u16,
    pub db_url: String,
}

impl Settings {
    pub fn from_env() -> Self {
        // `.env` 在仓库根目录时生效；不存在也不报错（生产用真实环境变量）
        let _ = dotenvy::dotenv();

        let app_name = env("APP_NAME", "rsboot-demo");
        let host = env("HOST", "127.0.0.1");
        let port = env("PORT", "8011").parse::<u16>().unwrap_or(8011);
        let db_url = env("DB_URL", "sqlite:///./rsboot-demo.db");
        Self {
            app_name,
            host,
            port,
            db_url,
        }
    }

    /// `host:port`，日志与模拟请求都用到。
    pub fn bind(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

/// 把示例项目参数映射成 rsboot 的配置对象。
pub fn app_config(s: &Settings) -> Config {
    Config::new()
        // 显式声明环境：不写会在启动时打印"按编译模式推断"的提示
        .set("app.env", "dev")
        .set("http.bind", s.bind())
        // /docs、/redoc、/openapi.json
        .set("http.docs", "true")
        // 响应体由 common::resp 自己包（{code,msg,data}，与 fastapi-demo 同形状），
        // 所以关掉 rsboot 自带的 envelope，避免包两层
        .set("http.envelope", "false")
        .set("http.drain_secs", "1")
}

fn env(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}
