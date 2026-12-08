//! 跨模块基础设施：一个类一个文件，文件名就是类型名。
//!
//! 对应 Python 版的 `common/` 包。所有类型和工具函数都在这里 re-export，
//! 模块内统一 `use crate::common::{Foo, Bar};`，不再写二级模块路径。

mod settings;
pub use settings::*;

mod biz_error;
pub use biz_error::*;

mod model;
pub use model::*;

mod list_query;
pub use list_query::*;

mod batch_ids;
pub use batch_ids::*;

mod bind_ids;
pub use bind_ids::*;

mod batch_items;
pub use batch_items::*;

mod status_value;
pub use status_value::*;

mod page_data;
pub use page_data::*;

mod batch_failure;
pub use batch_failure::*;

mod batch_remove;
pub use batch_remove::*;

mod crud_service;
pub use crud_service::*;

mod user_group_rel;
pub use user_group_rel::*;

mod resp;
pub use resp::*;

mod security;
pub use security::*;

mod ids;
pub use ids::*;

mod tree;
pub use tree::*;
