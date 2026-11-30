//! `MenuParam` 的出参对象：只暴露该给前端看的列（去掉了 password / deleted_at）。

use super::MenuParam;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = MenuParam)]
pub struct MenuParamVo {
    pub id: i64,
    pub menu_id: i64,
    pub name: String,
    pub value: Option<String>,
    #[serde(rename = "type")]
    pub param_type: Option<String>,
}
