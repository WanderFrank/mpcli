use reqwest::Client;
use serde::Serialize;
use serde_json::{json, Value};

use super::auth::normalize_host;
use super::types::{strip_html, ApiDateTime, ApiResponse, EntityLink, Pagination};
use super::ApiError;

pub const CHATS_PAGE_LIMIT: u32 = 50;
pub const CHATS_SEARCH_LIMIT: u32 = 50;

const CHAT_LIST_SEARCH_ENDPOINT: &str = "/api/v3/chatListSearch";

#[derive(Debug, Clone)]
pub struct ChatItem {
    pub content_type: String,
    pub id: String,
    pub title: String,
    pub preview: String,
    pub time: String,
    pub unread: bool,
    pub unread_count: u64,
    /// Personal pin for the current user (`isAttached`).
    pub is_attached: bool,
    /// Pinned for everyone (`isAttachedForever` / active `attachedTill`).
    pub pinned_for_all: bool,
    pub is_private: bool,
    /// Megaplan Topic notifications. `false` means the chat is muted.
    /// Missing values default to on so a list is not drawn as muted.
    pub subscribed: bool,
}

impl ChatItem {
    pub fn is_topic(&self) -> bool {
        self.content_type == "Topic"
    }

    pub fn is_employee(&self) -> bool {
        self.content_type == "Employee"
    }

    pub fn link(&self) -> EntityLink {
        EntityLink {
            content_type: self.content_type.clone(),
            id: self.id.clone(),
        }
    }

    pub fn browser_url(&self, host: &str) -> String {
        let host = normalize_host(host);
        if self.is_employee() {
            format!("{host}/staff/{}/card/", self.id)
        } else {
            format!("{host}/discuss/chat/{}/", self.id)
        }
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
    #[serde(skip_serializing_if = "Option::is_none")]
    filters: Option<&'a [&'a str]>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChatSearchQuery<'a> {
    endpoint: &'a str,
    query_search: &'a str,
    limit: u32,
    fields: Value,
    only_requested_fields: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_after: Option<&'a EntityLink>,
}

fn topic_list_fields() -> Value {
    json!([
        "name",
        "isPrivate",
        "isUnread",
        "unreadCommentsCount",
        "isAttached",
        "isAttachedForever",
        "attachedTill",
        "subscribed",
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

/// Flat fields only — nested objects break Megaplan autocomplete field wrapping
/// on the Topic|Employee union (`Cannot access offset of type stdClass on array`).
fn chat_search_fields() -> Value {
    json!([
        "name",
        "firstName",
        "lastName",
        "middleName",
        "position",
        "isPrivate",
        "isUnread",
        "unreadCommentsCount",
        "isAttached",
        "subscribed",
        "timeCreated"
    ])
}

pub async fn fetch_chats(
    client: &Client,
    host: &str,
    access_token: &str,
    limit: u32,
    page_after: Option<&EntityLink>,
) -> Result<ChatsPage, ApiError> {
    let regular = fetch_attached_first(client, host, access_token, limit, page_after).await?;
    // Corporate ("pinned for all") chats are excluded from attachedFirst — prepend on first page only.
    if page_after.is_some() {
        return Ok(regular);
    }
    let corporate = fetch_corporate_chats(client, host, access_token, limit).await?;
    Ok(merge_corporate_first(corporate, regular))
}

async fn fetch_attached_first(
    client: &Client,
    host: &str,
    access_token: &str,
    limit: u32,
    page_after: Option<&EntityLink>,
) -> Result<ChatsPage, ApiError> {
    let query = ChatsQuery {
        limit,
        fields: topic_list_fields(),
        page_after,
        filters: None,
    };
    let encoded = urlencoding::encode(&serde_json::to_string(&query)?).into_owned();
    let url = format!(
        "{}/api/v3/topic/attachedFirst?{encoded}",
        normalize_host(host)
    );
    fetch_chats_url(client, access_token, &url, false).await
}

/// Topics pinned for everyone (`isAttachedForever` / active `attachedTill`).
async fn fetch_corporate_chats(
    client: &Client,
    host: &str,
    access_token: &str,
    limit: u32,
) -> Result<ChatsPage, ApiError> {
    let query = ChatsQuery {
        limit,
        fields: topic_list_fields(),
        page_after: None,
        filters: Some(&["CorporateDiscussionsOnly"]),
    };
    let encoded = urlencoding::encode(&serde_json::to_string(&query)?).into_owned();
    let url = format!("{}/api/v3/topic?{encoded}", normalize_host(host));
    let mut page = fetch_chats_url(client, access_token, &url, false).await?;
    for item in &mut page.items {
        item.pinned_for_all = true;
    }
    Ok(page)
}

fn merge_corporate_first(corporate: ChatsPage, regular: ChatsPage) -> ChatsPage {
    let corporate_ids: std::collections::HashSet<_> =
        corporate.items.iter().map(|c| c.id.clone()).collect();
    let mut items = corporate.items;
    items.extend(
        regular
            .items
            .into_iter()
            .filter(|c| !corporate_ids.contains(&c.id)),
    );
    ChatsPage {
        items,
        pagination: regular.pagination,
    }
}

pub async fn search_chats(
    client: &Client,
    host: &str,
    access_token: &str,
    query_search: &str,
    limit: u32,
    page_after: Option<&EntityLink>,
) -> Result<ChatsPage, ApiError> {
    let query = ChatSearchQuery {
        endpoint: CHAT_LIST_SEARCH_ENDPOINT,
        query_search,
        limit,
        fields: chat_search_fields(),
        only_requested_fields: true,
        page_after,
    };
    let encoded = urlencoding::encode(&serde_json::to_string(&query)?).into_owned();
    let url = format!(
        "{}/api/v3/autocomplete?{encoded}",
        normalize_host(host)
    );
    fetch_chats_url(client, access_token, &url, true).await
}

/// Mark a topic read the same way the Megaplan chat menu does.
/// Unread comments: `POST /api/v3/topic/{id}/comments/markAsRead`.
/// Topic flag only: `POST /api/v3/topic/{id}/read`.
pub async fn mark_chat_read(
    client: &Client,
    host: &str,
    access_token: &str,
    topic_id: &str,
    unread_count: u64,
) -> Result<(), ApiError> {
    let host = normalize_host(host);
    let url = if unread_count > 0 {
        format!("{host}/api/v3/topic/{topic_id}/comments/markAsRead")
    } else {
        format!("{host}/api/v3/topic/{topic_id}/read")
    };

    let resp = client
        .post(&url)
        .header("Authorization", format!("Bearer {access_token}"))
        .header("Accept", "application/json")
        .header("Content-Type", "application/json")
        .body("{}")
        .send()
        .await?;

    let status = resp.status();
    let text = resp.text().await?;
    if status.as_u16() == 401 {
        return Err(ApiError::Unauthorized);
    }
    if !status.is_success() {
        return Err(ApiError::Http {
            status: status.as_u16(),
            body: text,
        });
    }

    let parsed: ApiResponse<Value> = serde_json::from_str(&text)?;
    if parsed.meta.status == 401 {
        return Err(ApiError::Unauthorized);
    }
    if parsed.meta.status >= 400 {
        return Err(ApiError::Http {
            status: parsed.meta.status as u16,
            body: text,
        });
    }
    Ok(())
}

/// Turn Topic notifications on or off the same way the Megaplan chat menu does.
/// `POST /api/v3/topic` with `{contentType:"Topic", id, subscribed}`.
pub async fn set_topic_subscribed(
    client: &Client,
    host: &str,
    access_token: &str,
    topic_id: &str,
    subscribed: bool,
) -> Result<(), ApiError> {
    let url = format!("{}/api/v3/topic", normalize_host(host));
    let body = json!({
        "contentType": "Topic",
        "id": topic_id,
        "subscribed": subscribed,
    });

    let resp = client
        .post(&url)
        .header("Authorization", format!("Bearer {access_token}"))
        .header("Accept", "application/json")
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await?;

    let status = resp.status();
    let text = resp.text().await?;
    if status.as_u16() == 401 {
        return Err(ApiError::Unauthorized);
    }
    if !status.is_success() {
        return Err(ApiError::Http {
            status: status.as_u16(),
            body: text,
        });
    }

    let parsed: ApiResponse<Value> = serde_json::from_str(&text)?;
    if parsed.meta.status == 401 {
        return Err(ApiError::Unauthorized);
    }
    if parsed.meta.status >= 400 {
        return Err(ApiError::Http {
            status: parsed.meta.status as u16,
            body: text,
        });
    }
    Ok(())
}

/// Create or reopen a private chat with an employee; returns the Topic id.
pub async fn start_chat_with_employee(
    client: &Client,
    host: &str,
    access_token: &str,
    employee_id: &str,
) -> Result<String, ApiError> {
    let url = format!("{}/api/v3/topic", normalize_host(host));
    // createOrUpdate returns a single Topic in `data` (not an array).
    let body = json!({
        "contentType": "Topic",
        "participants": [{
            "contentType": "Employee",
            "id": employee_id
        }]
    });

    let resp = client
        .post(&url)
        .header("Authorization", format!("Bearer {access_token}"))
        .header("Accept", "application/json")
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await?;

    let status = resp.status();
    let text = resp.text().await?;
    if status.as_u16() == 401 {
        return Err(ApiError::Unauthorized);
    }
    if !status.is_success() {
        return Err(ApiError::Http {
            status: status.as_u16(),
            body: text,
        });
    }

    let parsed: ApiResponse<Value> = serde_json::from_str(&text)?;
    if parsed.meta.status == 401 {
        return Err(ApiError::Unauthorized);
    }
    if parsed.meta.status >= 400 {
        return Err(ApiError::Http {
            status: parsed.meta.status as u16,
            body: text,
        });
    }

    let topic = match parsed.data {
        Value::Array(mut items) => items.remove(0),
        Value::Object(_) => parsed.data,
        other => {
            return Err(ApiError::Http {
                status: 500,
                body: format!("unexpected topic create data: {other}"),
            });
        }
    };
    match topic.get("id") {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(Value::Number(n)) => Ok(n.to_string()),
        _ => Err(ApiError::Http {
            status: 500,
            body: "topic create response missing id".into(),
        }),
    }
}

async fn fetch_chats_url(
    client: &Client,
    access_token: &str,
    url: &str,
    allow_employees: bool,
) -> Result<ChatsPage, ApiError> {
    let resp = client
        .get(url)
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
        .filter_map(|v| {
            let ct = v.get("contentType").and_then(|c| c.as_str())?;
            match ct {
                "Topic" => parse_topic(v),
                "Employee" if allow_employees => parse_employee(v),
                _ => None,
            }
        })
        .collect();

    Ok(ChatsPage {
        items,
        pagination: parsed.meta.pagination,
    })
}

fn parse_topic(value: Value) -> Option<ChatItem> {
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
        content_type: "Topic".into(),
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
        pinned_for_all: topic_pinned_for_all(&value),
        is_private: value
            .get("isPrivate")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        subscribed: value
            .get("subscribed")
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
    })
}

fn parse_employee(value: Value) -> Option<ChatItem> {
    let id = match value.get("id")? {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return None,
    };
    let title = person_name(&value);
    if title.is_empty() {
        return None;
    }
    let preview = value
        .get("position")
        .and_then(json_string)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "сотрудник · Enter открыть чат".into());

    Some(ChatItem {
        content_type: "Employee".into(),
        id,
        title,
        preview,
        time: String::new(),
        unread: false,
        unread_count: 0,
        is_attached: false,
        pinned_for_all: false,
        is_private: true,
        subscribed: true,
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

fn topic_pinned_for_all(value: &Value) -> bool {
    if value
        .get("isAttachedForever")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        return true;
    }
    let Some(till) = value.get("attachedTill").and_then(parse_time) else {
        return false;
    };
    let today = chrono::Utc::now().date_naive();
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&till) {
        return dt.date_naive() >= today;
    }
    let date_part: String = till.chars().take(10).collect();
    chrono::NaiveDate::parse_from_str(&date_part, "%Y-%m-%d")
        .map(|d| d >= today)
        .unwrap_or(false)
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
