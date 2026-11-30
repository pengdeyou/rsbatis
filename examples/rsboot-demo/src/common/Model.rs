//! 实体模型协议：通用 CRUD 需要从实体上知道的全部信息。
//!
//! Python 版靠 SQLAlchemy 的运行时反射拿到"列名 / 类型 / 默认值"，Rust 没有这层，
//! 所以每个实体在定义处用 `#[derive(Model)]`（`model-derive/`）把同样的信息**声明一次**：
//!
//! ```ignore
//! #[derive(Entity, FromRow, Serialize, Deserialize, Model)]
//! #[rsbatis(table = "tb_sys_dict_type")]
//! #[model(name = "DictType", vo = DictTypeVo, search(name, param_type), order(id), status = status)]
//! pub struct DictType {
//!     #[rsbatis(primary_key, snowflake)] pub id: i64,
//!     pub name: String,
//!     #[rsbatis(column = "type")] #[model(json = "type")] pub param_type: String,
//!     #[model(default = 1)] pub status: i64,
//!     #[rsbatis(column = "desc")] #[model(json = "desc")] pub description: Option<String>,
//!     pub created_at: Option<NaiveDateTime>,
//!     pub updated_at: Option<NaiveDateTime>,
//!     pub deleted_at: Option<NaiveDateTime>,
//! }
//! ```
//!
//! 派生宏从字段本身推导，不再逐字段重复书写：
//!
//! - 列名：`#[rsbatis(column = "...")]`，缺省用字段名；
//! - JSON 名：字段名，`#[model(json = "...")]` 覆盖（`param_type` → `type`）；
//! - 过滤/排序键：默认同 JSON 名，`#[model(filter = "...")]` 覆盖（列 `desc`、JSON `description`）；
//! - 过滤/排序类型：字段类型，`Option<T>` 自动取 `T`；
//! - 默认值：`Default::default()`，`#[model(default = ...)]` 覆盖（`status = 1`）；
//! - 搜索 / 默认排序 / 唯一键 / 状态列：结构体级 `#[model(...)]`；
//! - 软删除与时间戳：按字段名自动识别（`is_deleted` / `deleted_at` / `created_at` / `updated_at`）。
//!
//! 生成的是纯数据 + 纯函数，没有任何运行时反射；写错字段名仍然是 rustc 报错，
//! 而不是运行期静默忽略。

use crate::common::BizError;
use chrono::NaiveDateTime;
use rsbatis::Expr;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Map, Value};

/// 入参补丁：DTO 序列化后的 `key → value`，只包含"客户端真的传了"的字段。
pub type Patch = Map<String, Value>;

/// 一个可被通用 CRUD 驱动的实体。
pub trait Model:
    rsbatis::Entity + rsbatis::FromRow + Clone + Default + Serialize + Send + 'static
{
    /// 出参对象：隐藏 password、deleted_at 这类不该给前端的列。
    type Vo: Serialize + for<'a> From<&'a Self>;

    /// 日志/错误里的人类可读名（`User`）。
    const NAME: &'static str;
    /// 关键字模糊搜索覆盖的列（JSON 名）。
    const SEARCH: &'static [&'static str];
    /// 默认排序（JSON 名），按顺序升序。
    const ORDER: &'static [&'static str];
    /// 单列唯一约束（JSON 名）；写入前预检，冲突返回 409。
    const UNIQUE: &'static [&'static str];
    /// 是否有 `is_deleted` 列。
    const HAS_IS_DELETED: bool;
    /// 是否有 `deleted_at` 列。
    const HAS_DELETED_AT: bool;
    /// 状态列名（`status` / `enable`）；没有状态列的实体为 `None`，不注册状态切换端点。
    const STATUS_COL: Option<&'static str>;

    fn id(&self) -> i64;
    fn set_id(&mut self, id: i64);
    fn id_eq(id: i64) -> Expr;
    fn id_ne(id: i64) -> Expr;
    /// 软删除过滤条件：未删除的行。
    fn active() -> Vec<Expr>;
    /// 把补丁写进实体：只写补丁里出现且非 null 的键，类型不对 → 422。
    fn apply(&mut self, patch: &Patch) -> Result<(), BizError>;
    /// 单列等值过滤；`None` 表示"这个列不支持过滤"。
    fn filter_expr(key: &str, raw: &str) -> Option<Result<Expr, BizError>>;
    fn like_expr(key: &str, pattern: &str) -> Option<Expr>;
    /// 排序列；`None` 表示不支持按它排序。
    fn sort_expr(key: &str) -> Option<Expr>;

    fn vo(&self) -> Self::Vo {
        Self::Vo::from(self)
    }

    fn touch_create(&mut self, now: NaiveDateTime);
    fn touch_update(&mut self, now: NaiveDateTime);
}

/// 把查询串里的一个字符串按目标列的类型解析。
///
/// 先尝试数字 / 布尔（JSON 原生类型），失败再按字符串重试一次——
/// 这样 `?status=1` 能进 `Column<i32>`，`?username=admin` 能进 `Column<String>`，
/// 而 `?status=abc` 得到明确的 422，不会被静默当成 0。
pub fn parse_value<T: DeserializeOwned>(raw: &str) -> Result<T, BizError> {
    let trimmed = raw.trim();
    let candidate: Value = if let Ok(n) = trimmed.parse::<i64>() {
        json!(n)
    } else if let Ok(f) = trimmed.parse::<f64>() {
        json!(f)
    } else if trimmed.eq_ignore_ascii_case("true") {
        json!(true)
    } else if trimmed.eq_ignore_ascii_case("false") {
        json!(false)
    } else {
        json!(raw)
    };

    serde_json::from_value::<T>(candidate.clone())
        .or_else(|_| serde_json::from_value::<T>(json!(raw)))
        .map_err(|e| BizError::validation(format!("值 `{raw}` 类型不合法：{e}")))
}

/// 补丁里的值转成"能再解析回列类型"的字符串（唯一性预检用）。
pub fn value_to_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// DTO → 补丁。DTO 上 `skip_serializing_if = "Option::is_none"` 的字段不会出现在
/// 补丁里，正好对应 FastAPI 的 `exclude_unset=True, exclude_none=True`。
pub fn patch_of<T: Serialize>(dto: &T) -> Result<Patch, BizError> {
    match serde_json::to_value(dto) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(other) => Err(BizError::bad_request(format!(
            "入参必须是 JSON 对象，收到 {}",
            other
        ))),
        Err(e) => Err(BizError::validation(format!("入参序列化失败：{e}"))),
    }
}
