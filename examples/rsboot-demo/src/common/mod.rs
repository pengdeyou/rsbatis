//! 跨模块基础设施：一个类一个文件，文件名就是类型名。
//!
//! 对应 Python 版的 `common/` 包。所有类型和工具函数都在这里 re-export，
//! 模块内统一 `use crate::common::{Foo, Bar};`，不再写二级模块路径。

#[path = "Settings.rs"]
mod settings;
pub use settings::*;

#[path = "BizError.rs"]
mod biz_error;
pub use biz_error::*;

#[path = "Model.rs"]
mod model;
pub use model::*;

#[path = "ListQuery.rs"]
mod list_query;
pub use list_query::*;

#[path = "BatchIds.rs"]
mod batch_ids;
pub use batch_ids::*;

#[path = "BindIds.rs"]
mod bind_ids;
pub use bind_ids::*;

#[path = "BatchItems.rs"]
mod batch_items;
pub use batch_items::*;

#[path = "StatusValue.rs"]
mod status_value;
pub use status_value::*;

#[path = "PageData.rs"]
mod page_data;
pub use page_data::*;

#[path = "BatchFailure.rs"]
mod batch_failure;
pub use batch_failure::*;

#[path = "BatchRemove.rs"]
mod batch_remove;
pub use batch_remove::*;

#[path = "CrudService.rs"]
mod crud_service;
pub use crud_service::*;

#[path = "UserGroupRel.rs"]
mod user_group_rel;
pub use user_group_rel::*;

#[path = "Resp.rs"]
mod resp;
pub use resp::*;

#[path = "Security.rs"]
mod security;
pub use security::*;

#[path = "Ids.rs"]
mod ids;
pub use ids::*;

#[path = "Tree.rs"]
mod tree;
pub use tree::*;
