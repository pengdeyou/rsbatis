use super::ModuleMenu;
use rsboot_demo_model::Vo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Vo)]
#[vo(entity = ModuleMenu)]
pub struct ModuleMenuVo {
    pub id: i64,
    pub module_id: String,
    pub menu_id: i64,
}
