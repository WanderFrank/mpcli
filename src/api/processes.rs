use reqwest::Client;
use serde::Serialize;
use serde_json::{json, Value};

use super::auth::normalize_host;
use super::types::{ApiDateTime, ApiResponse, EntityLink, Pagination};
use super::ApiError;

pub const DEALS_PAGE_LIMIT: u32 = 50;

#[derive(Debug, Clone)]
pub struct ProgramItem {
    pub id: String,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone)]
pub struct ProcessFilterItem {
    /// Local filter id (`all` or numeric), without program prefix when possible.
    pub id: String,
    pub title: String,
    pub count: Option<u64>,
}

impl ProcessFilterItem {
    pub fn display_title(&self) -> &str {
        if self.title.is_empty() {
            self.id.as_str()
        } else {
            self.title.as_str()
        }
    }
}

#[derive(Debug, Clone)]
pub struct DealItem {
    pub id: String,
    pub title: String,
    pub number: String,
    pub state: String,
    pub contractor: String,
    pub time: String,
}

impl DealItem {
    pub fn link(&self) -> EntityLink {
        EntityLink {
            content_type: "Deal".into(),
            id: self.id.clone(),
        }
    }

    pub fn browser_url(&self, host: &str) -> String {
        let host = normalize_host(host);
        format!("{host}/deals/{}/card/", self.id)
    }
}

#[derive(Debug, Clone)]
pub struct DealsPage {
    pub items: Vec<DealItem>,
    pub pagination: Option<Pagination>,
}

/// Composite TradeFilter id: `{programId}/{filterId}`.
pub fn composite_filter_id(program_id: &str, filter_id: &str) -> String {
    if filter_id.contains('/') {
        filter_id.to_string()
    } else {
        format!("{program_id}/{filter_id}")
    }
}

/// Strip `{programId}/` prefix when present.
pub fn local_filter_id(filter_id: &str, program_id: &str) -> String {
    let prefix = format!("{program_id}/");
    filter_id
        .strip_prefix(&prefix)
        .unwrap_or(filter_id)
        .to_string()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProgramsQuery {
    limit: u32,
    fields: Value,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DealsQuery<'a> {
    limit: u32,
    fields: Value,
    /// Must be an entity link only (`contentType` + `id`). Extra fields → HTTP 422.
    filter: TradeFilterRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_after: Option<&'a EntityLink>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TradeFilterRef {
    content_type: &'static str,
    id: String,
}

fn program_fields() -> Value {
    json!(["name", "isActive"])
}

fn deal_list_fields() -> Value {
    json!([
        "name",
        "number",
        "timeUpdated",
        { "state": ["name"] },
        { "contractor": ["name"] }
    ])
}

pub async fn fetch_programs(
    client: &Client,
    host: &str,
    access_token: &str,
) -> Result<Vec<ProgramItem>, ApiError> {
    let query = ProgramsQuery {
        limit: 200,
        fields: program_fields(),
    };
    let encoded = urlencoding::encode(&serde_json::to_string(&query)?).into_owned();
    let url = format!("{}/api/v3/program?{encoded}", normalize_host(host));

    let resp = client
        .get(&url)
        .header("Authorization", format!("Bearer {access_token}"))
        .header("Accept", "application/json")
        .send()
        .await?;

    let status = resp.status();
    let body = resp.text().await?;
    if status.as_u16() == 401 {
        return Err(ApiError::Unauthorized);
    }
    if !status.is_success() {
        return Err(ApiError::Http {
            status: status.as_u16(),
            body,
        });
    }

    let parsed: ApiResponse<Vec<Value>> = serde_json::from_str(&body)?;
    if parsed.meta.status == 401 {
        return Err(ApiError::Unauthorized);
    }
    if parsed.meta.status >= 400 {
        return Err(ApiError::Http {
            status: parsed.meta.status as u16,
            body,
        });
    }

    Ok(parsed
        .data
        .into_iter()
        .filter_map(parse_program)
        .filter(|p| p.is_active)
        .collect())
}

pub async fn fetch_process_filters(
    client: &Client,
    host: &str,
    access_token: &str,
    program_id: &str,
) -> Result<Vec<ProcessFilterItem>, ApiError> {
    let url = format!(
        "{}/api/v3/tradeFilter/{program_id}",
        normalize_host(host)
    );

    let resp = client
        .get(&url)
        .header("Authorization", format!("Bearer {access_token}"))
        .header("Accept", "application/json")
        .send()
        .await?;

    let status = resp.status();
    let body = resp.text().await?;
    if status.as_u16() == 401 {
        return Err(ApiError::Unauthorized);
    }
    if !status.is_success() {
        return Err(ApiError::Http {
            status: status.as_u16(),
            body,
        });
    }

    let parsed: ApiResponse<Vec<Value>> = serde_json::from_str(&body)?;
    if parsed.meta.status == 401 {
        return Err(ApiError::Unauthorized);
    }
    if parsed.meta.status >= 400 {
        return Err(ApiError::Http {
            status: parsed.meta.status as u16,
            body,
        });
    }

    Ok(parsed
        .data
        .into_iter()
        .filter_map(|v| parse_process_filter(v, program_id))
        .collect())
}

pub async fn fetch_deals(
    client: &Client,
    host: &str,
    access_token: &str,
    program_id: &str,
    filter_id: &str,
    limit: u32,
    page_after: Option<&EntityLink>,
) -> Result<DealsPage, ApiError> {
    let filter = TradeFilterRef {
        content_type: "TradeFilter",
        id: composite_filter_id(program_id, filter_id),
    };
    let query = DealsQuery {
        limit,
        fields: deal_list_fields(),
        filter,
        page_after,
    };
    let encoded = urlencoding::encode(&serde_json::to_string(&query)?).into_owned();
    let url = format!("{}/api/v3/deal?{encoded}", normalize_host(host));

    let resp = client
        .get(&url)
        .header("Authorization", format!("Bearer {access_token}"))
        .header("Accept", "application/json")
        .send()
        .await?;

    let status = resp.status();
    let body = resp.text().await?;
    if status.as_u16() == 401 {
        return Err(ApiError::Unauthorized);
    }
    if !status.is_success() {
        return Err(ApiError::Http {
            status: status.as_u16(),
            body,
        });
    }

    let parsed: ApiResponse<Vec<Value>> = serde_json::from_str(&body)?;
    if parsed.meta.status == 401 {
        return Err(ApiError::Unauthorized);
    }
    if parsed.meta.status >= 400 {
        return Err(ApiError::Http {
            status: parsed.meta.status as u16,
            body,
        });
    }

    let items = parsed.data.into_iter().filter_map(parse_deal).collect();
    Ok(DealsPage {
        items,
        pagination: parsed.meta.pagination,
    })
}

fn parse_program(value: Value) -> Option<ProgramItem> {
    let id = json_id(value.get("id")?)?;
    let name = value
        .get("name")
        .and_then(json_string)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("Схема #{id}"));
    let is_active = value
        .get("isActive")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    Some(ProgramItem {
        id,
        name,
        is_active,
    })
}

fn parse_process_filter(value: Value, program_id: &str) -> Option<ProcessFilterItem> {
    let raw_id = json_id(value.get("id")?)?;
    let id = local_filter_id(&raw_id, program_id);
    let title = value
        .get("title")
        .and_then(json_string)
        .or_else(|| value.get("systemName").and_then(json_string))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| id.clone());
    let count = value.get("count").and_then(|v| v.as_u64());
    Some(ProcessFilterItem { id, title, count })
}

fn parse_deal(value: Value) -> Option<DealItem> {
    let id = json_id(value.get("id")?)?;
    let number = value
        .get("number")
        .and_then(json_string)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_default();
    let name = value
        .get("name")
        .and_then(json_string)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let title = name
        .or_else(|| {
            if number.is_empty() {
                None
            } else {
                Some(format!("#{number}"))
            }
        })
        .unwrap_or_else(|| format!("Deal {id}"));

    let state = value
        .get("state")
        .and_then(|s| s.get("name"))
        .and_then(json_string)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_default();
    let contractor = value
        .get("contractor")
        .and_then(|c| c.get("name"))
        .and_then(json_string)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_default();
    let time = value
        .get("timeUpdated")
        .and_then(parse_time)
        .unwrap_or_default();

    Some(DealItem {
        id,
        title,
        number,
        state,
        contractor,
        time,
    })
}

fn parse_time(value: &Value) -> Option<String> {
    serde_json::from_value::<ApiDateTime>(value.clone())
        .ok()
        .map(|t| t.as_str().to_string())
        .or_else(|| json_string(value))
}

fn json_id(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn json_string(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}
