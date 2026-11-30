//! `ListQuery`：分页 / 关键字 / 排序 / 任意列过滤的查询入参。

use crate::common::BizError;
use rsboot::Request;

/// 分页与筛选参数。
///
/// 除这 5 个保留键之外的查询串键都当作"任意列等值过滤"（同 fastapi-demo）。
#[derive(Debug, Clone)]
pub struct ListQuery {
    pub page_no: u64,
    pub page_size: u64,
    pub keyword: Option<String>,
    pub sort_by: Option<String>,
    pub sort: String,
    pub filters: Vec<(String, String)>,
}

/// 与分页无关的保留参数：出现在这里就不当作列过滤。
pub const RESERVED: &[&str] = &["pageNo", "pageSize", "keyword", "sortBy", "sort"];

impl ListQuery {
    pub fn from_request(req: &Request) -> Result<Self, BizError> {
        let pairs: Vec<(String, String)> = serde_urlencoded::from_str(req.query)
            .map_err(|e| BizError::validation(format!("查询串解析失败：{e}")))?;

        let mut page_no = 1u64;
        let mut page_size = 10u64;
        let mut keyword = None;
        let mut sort_by = None;
        let mut sort = "asc".to_string();
        let mut filters = Vec::new();

        for (key, value) in pairs {
            match key.as_str() {
                "pageNo" => page_no = parse_page(value, "pageNo")?,
                "pageSize" => page_size = parse_page(value, "pageSize")?,
                "keyword" => {
                    let v = value.trim().to_string();
                    keyword = if v.is_empty() { None } else { Some(v) };
                }
                "sortBy" => {
                    let v = value.trim().to_string();
                    sort_by = if v.is_empty() { None } else { Some(v) };
                }
                "sort" => {
                    let v = value.to_ascii_lowercase();
                    if v != "asc" && v != "desc" {
                        return Err(BizError::bad_request(format!(
                            "sort 只支持 asc / desc，收到 `{value}`"
                        )));
                    }
                    sort = v;
                }
                _ => filters.push((key, value)),
            }
        }

        // 与 Python 版一致：页号从 1 开始，页宽 1..=200
        if page_no < 1 {
            page_no = 1;
        }
        page_size = page_size.clamp(1, 200);

        Ok(Self {
            page_no,
            page_size,
            keyword,
            sort_by,
            sort,
            filters,
        })
    }
}

fn parse_page(raw: String, name: &str) -> Result<u64, BizError> {
    raw.parse::<u64>()
        .map_err(|_| BizError::validation(format!("{name} 必须是正整数，收到 `{raw}`")))
}
