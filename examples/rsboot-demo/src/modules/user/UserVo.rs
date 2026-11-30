//! `User` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::User;
use chrono::NaiveDateTime;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = User)]
pub struct UserVo {
    pub id: i64,
    pub uuid: Option<String>,
    pub username: String,
    pub nick_name: Option<String>,
    pub side_mode: Option<String>,
    pub header_img: Option<String>,
    pub base_color: Option<String>,
    pub role_id: Option<i64>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub enable: i64,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
