//! `tb_sys_user` 表的实体：列与 Python 版 `User.py` 一一对应。
//!
//! 主键走 rsbatis 的 snowflake：`insert(&entity)` 时由驱动生成并返回，
//! 与 Python 版应用层 `next_id()` 等价，但不用自己拼时间戳。

use super::UserVo;
use chrono::NaiveDateTime;
use rsbatis::{Entity, FromRow};
use rsboot_demo_model::Model;
use serde::{Deserialize, Serialize};

#[derive(Entity, FromRow, Clone, Debug, Serialize, Deserialize, Model)]
#[rsbatis(table = "tb_sys_user")]
#[model(name = "User", vo = UserVo, search(username, nick_name, phone, email), order(id), unique(uuid, username), status = enable)]
pub struct User {
    #[rsbatis(primary_key, snowflake)]
    pub id: i64,
    pub uuid: Option<String>,
    pub username: String,
    pub password: Option<String>,
    pub nick_name: Option<String>,
    #[model(default = Some("dark".to_string()))]
    pub side_mode: Option<String>,
    pub header_img: Option<String>,
    #[model(default = Some("#fff".to_string()))]
    pub base_color: Option<String>,
    pub role_id: Option<i64>,
    pub phone: Option<String>,
    pub email: Option<String>,
    #[model(default = 1)]
    pub enable: i64,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
}
