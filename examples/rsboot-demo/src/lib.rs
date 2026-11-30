//! rsboot-demo：23 表权限中台示例。
//!
//! 分层与 `pbatis-examples/sample-project/fastapi-demo` 一一对应：
//!
//! ```text
//! common/      跨模块基础设施（配置 / 响应体 / 异常 / 主键 / 密码 / 通用 Service）
//! controller/  框架层：通用 CRUD 路由工厂 + 模块注册表
//! modules/     业务层：entity / dto / vo / service / controller 五件套
//! migrations/  建表 SQL（启动时由 rsboot 的迁移执行器跑）
//! ```
//!
//! 与 Python 版的对应关系见 README 的「分层对照」一节。

// 文件名与类型名一一对应（`UserGroup.rs` / `UserGroupVo.rs` / ...），
// 与 Python 版保持同名；因此关闭模块名的 non_snake_case 告警。
#![allow(non_snake_case)]
// ApiError 是 rsboot 的 handler 签名类型（约 144 字节），本工程无法瘦身。
#![allow(clippy::result_large_err)]

pub mod common;
pub mod controller;
pub mod modules;
