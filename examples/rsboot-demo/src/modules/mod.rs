//! 业务模块：与 Python 版 `modules/` 目录一一对应（23 张业务表 + 5 张关系表）。
//!
//! 每个类一个文件，文件名就是类型名：
//! `User.rs`（实体）、`UserCreateDto.rs` / `UserUpdateDto.rs`（入参）、
//! `UserVo.rs`（出参）、`UserService.rs`（业务规则）、`UserController.rs`（路由装配）。

pub mod app;
pub mod config;
pub mod dept;
pub mod dict_data;
pub mod dict_type;
pub mod link;
pub mod log;
pub mod menu;
pub mod menu_button;
pub mod menu_param;
pub mod module;
pub mod module_menu;
pub mod notice;
pub mod org;
pub mod permission;
pub mod post;
pub mod role;
pub mod role_button;
pub mod role_menu;
pub mod tenant;
pub mod user;
pub mod user_dept;
pub mod user_group;
pub mod user_role;
