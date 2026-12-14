use reqwest::Client;
use serde::Serialize;
use serde_json::{json, Value};

use super::auth::normalize_host;
use super::types::{strip_html, ApiDateTime, ApiResponse, EntityLink, Pagination};
use super::ApiError;

pub const CHATS_PAGE_LIMIT: u32 = 50;

#[derive(Debug, Clone)]
pub struct ChatItem {
    pub id: String,
    pub title: String,
    pub preview: String,
    pub time: String,
    pub unread: bool,
    pub unread_count: u64,
    pub is_attached: bool,
    pub is_private: bool,
}

impl ChatItem {
    pub fn link(&self) -> EntityLink {
        EntityLink {
            content_type: "Topic".into(),
            id: self.id.clone(),
        }
    }

    pub fn browser_url(&self, host: &str) -> String {
        format!("{}/discuss/chat/{}/", normalize_host(host), self.id)
    }
}

#[derive(Debug, Clone)]
pub struct ChatsPage {
    pub items: Vec<ChatItem>,
    pub pagination: Option<Pagination>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChatsQuery<'a> {
    limit: u32,
    fields: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_after: Option<&'a EntityLink>,
}

fn chat_fields() -> Value {
    json!([
        "name",
        "isPrivate",
        "isUnread",
        "unreadCommentsCount",
        "isAttached",
        "timeCreated",
        {
            "lastComment": [
                "content",
                "timeCreated",
                { "owner": ["name", "firstName", "lastName", "middleName"] }
            ]
        },
        {
            "visavis": ["name", "firstName", "lastName", "middleName"]
        }
    ])
}

pub async fn fetch_chats(
    client: &Client,
    host: &str,
    access_token: &str,
    limit: u32,
    page_after: Option<&EntityLink>,
) -> Result<ChatsPage, ApiError> {
    let query = ChatsQuery {
        limit,
        fields: chat_fields(),
        page_after,
    };
    let encoded = urlencoding::encode(&serde_json::to_string(&query)?).into_owned();
    let url = format!(
        "{}/api/v3/topic/attachedFirst?{encoded}",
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

    let items = parsed
        .data
        .into_iter()
        .filter(|v| v.get("contentType").and_then(|c| c.as_str()) == Some("Topic"))
        .filter_map(parse_chat)
        .collect();

    Ok(ChatsPage {
        items,
        pagination: parsed.meta.pagination,
    })
}

fn parse_chat(value: Value) -> Option<ChatItem> {
    let id = match value.get("id")? {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return None,
    };

    let name = value
        .get("name")
        .and_then(json_string)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let visavis_name = value.get("visavis").map(person_name).filter(|s| !s.is_empty());
    let title = name
        .or(visavis_name)
        .unwrap_or_else(|| format!("Topic #{id}"));

    let last = value.get("lastComment");
    let preview = last
        .and_then(|c| c.get("content"))
        .and_then(json_string)
        .map(|s| strip_html(&s))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_default();
    let author = last
        .and_then(|c| c.get("owner"))
        .map(person_name)
        .filter(|s| !s.is_empty());
    let preview = match (author, preview.is_empty()) {
        (Some(a), false) => format!("{a}: {preview}"),
        (Some(a), true) => a,
        (None, _) => preview,
    };

    let time = last
        .and_then(|c| c.get("timeCreated"))
        .and_then(parse_time)
        .or_else(|| value.get("timeCreated").and_then(parse_time))
        .unwrap_or_default();

    let unread_count = value
        .get("unreadCommentsCount")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let is_unread = value
        .get("isUnread")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let unread = is_unread || unread_count > 0;

    Some(ChatItem {
        id,
        title,
        preview,
        time,
        unread,
        unread_count,
        is_attached: value
            .get("isAttached")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        is_private: value
            .get("isPrivate")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
    })
}

fn person_name(value: &Value) -> String {
    if let Some(s) = value.get("name").and_then(json_string) {
        let t = s.trim();
        if !t.is_empty() {
            return t.to_string();
        }
    }
    let last = value
        .get("lastName")
        .and_then(json_string)
        .unwrap_or_default();
    let first = value
        .get("firstName")
        .and_then(json_string)
        .unwrap_or_default();
    let middle = value
        .get("middleName")
        .and_then(json_string)
        .unwrap_or_default();
    [last.as_str(), first.as_str(), middle.as_str()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_time(value: &Value) -> Option<String> {
    serde_json::from_value::<ApiDateTime>(value.clone())
        .ok()
        .map(|t| t.as_str().to_string())
        .or_else(|| json_string(value))
}

fn json_string(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}
