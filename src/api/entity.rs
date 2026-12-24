use std::collections::{HashMap, HashSet};

use reqwest::Client;
use serde::Serialize;
use serde_json::{json, Value};

use super::auth::normalize_host;
use super::types::{strip_html, ApiDateTime, ApiResponse, EntityLink};
use super::ApiError;
use crate::url::EntityRef;

pub const COMMENTS_PAGE_LIMIT: u32 = 50;

#[derive(Debug, Clone)]
pub struct EntityDetail {
    pub content_type: String,
    pub id: String,
    pub title: String,
    pub description: String,
    pub comments: Vec<CommentItem>,
    pub comments_has_more: bool,
    /// Topic notifications. Non-topics stay `true`. Missing Topic values default to on.
    pub subscribed: bool,
}

#[derive(Debug, Clone)]
pub struct CommentItem {
    pub id: String,
    pub author: String,
    pub time: String,
    pub text: String,
    pub likes_count: u64,
    pub views_count: u64,
    pub attaches_count: u64,
    pub attach_names: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CommentsPage {
    pub items: Vec<CommentItem>,
    pub has_more: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CommentsQuery<'a> {
    limit: u32,
    fields: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_after: Option<&'a EntityLink>,
}

fn comment_fields() -> Value {
    // Nested owner fields — without them API returns only {contentType,id}.
    json!([
        "attaches",
        "attachesCount",
        "content",
        "timeCreated",
        "likesCount",
        "interactionsCounters",
        {
            "owner": ["name", "firstName", "lastName", "middleName"]
        }
    ])
}

pub async fn fetch_entity_detail(
    client: &Client,
    host: &str,
    access_token: &str,
    entity: &EntityRef,
) -> Result<EntityDetail, ApiError> {
    let mut target = entity.clone();
    // Comment → load parent card (and keep comment thread on parent).
    if target.content_type == "Comment" {
        if let Some(parent) = target.subject.as_deref() {
            target = parent.clone();
        } else {
            let comment =
                get_json(client, host, access_token, &api_segment("Comment"), &target.id).await?;
            if let Some(parent) = comment.get("subject").and_then(EntityRef::from_json) {
                target = parent;
            } else {
                return Ok(detail_from_value(
                    "Comment",
                    &target.id,
                    &comment,
                    CommentsPage {
                        items: Vec::new(),
                        has_more: false,
                    },
                ));
            }
        }
    }

    let segment = api_segment(&target.content_type);
    let entity_json = get_json(client, host, access_token, &segment, &target.id).await?;
    let comments = fetch_comments(client, host, access_token, &segment, &target.id, None)
        .await
        .unwrap_or_else(|_| CommentsPage {
            items: Vec::new(),
            has_more: false,
        });

    Ok(detail_from_value(
        &target.content_type,
        &target.id,
        &entity_json,
        comments,
    ))
}

pub async fn fetch_comments(
    client: &Client,
    host: &str,
    access_token: &str,
    segment: &str,
    id: &str,
    page_after: Option<&EntityLink>,
) -> Result<CommentsPage, ApiError> {
    let query = CommentsQuery {
        limit: COMMENTS_PAGE_LIMIT,
        fields: comment_fields(),
        page_after,
    };
    let encoded = urlencoding::encode(&serde_json::to_string(&query)?).into_owned();
    let url = format!(
        "{}/api/v3/{segment}/{id}/comments?{encoded}",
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

    let has_more = parsed
        .meta
        .pagination
        .as_ref()
        .and_then(|p| p.has_more_next)
        .unwrap_or(false);

    let mut raw: Vec<Value> = parsed
        .data
        .into_iter()
        .filter(|v| v.get("contentType").and_then(|c| c.as_str()) == Some("Comment"))
        .collect();

    // List endpoint sometimes returns hollow stubs (no content/owner/time) —
    // the same id is complete when fetched individually.
    for item in &mut raw {
        if !is_list_stub(item) {
            continue;
        }
        let Some(cid) = comment_id(item) else {
            continue;
        };
        if let Ok(full) = get_json(client, host, access_token, "comment", &cid).await {
            *item = full;
        }
    }

    let mut name_by_owner = collect_owner_names(&raw);
    let missing_owners = missing_owner_refs(&raw, &name_by_owner);
    for (content_type, owner_id) in missing_owners {
        let seg = api_segment(&content_type);
        let fields = json!(["name", "firstName", "lastName", "middleName"]);
        if let Ok(person) =
            get_json_with_fields(client, host, access_token, &seg, &owner_id, Some(fields)).await
        {
            let name = extract_person_name(&person);
            if !name.is_empty() {
                name_by_owner.insert(owner_cache_key(&content_type, &owner_id), name);
            }
        }
    }

    let items = raw
        .into_iter()
        .filter_map(|v| parse_comment(v, &name_by_owner))
        .filter(|c| !is_blank_comment(c))
        .collect();

    Ok(CommentsPage { items, has_more })
}

async fn get_json(
    client: &Client,
    host: &str,
    access_token: &str,
    segment: &str,
    id: &str,
) -> Result<Value, ApiError> {
    get_json_with_fields(client, host, access_token, segment, id, None).await
}

async fn get_json_with_fields(
    client: &Client,
    host: &str,
    access_token: &str,
    segment: &str,
    id: &str,
    fields: Option<Value>,
) -> Result<Value, ApiError> {
    let mut url = format!("{}/api/v3/{segment}/{id}", normalize_host(host));
    if let Some(fields) = fields {
        let q = json!({ "fields": fields });
        let encoded = urlencoding::encode(&serde_json::to_string(&q)?).into_owned();
        url.push('?');
        url.push_str(&encoded);
    }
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

    let parsed: ApiResponse<Value> = serde_json::from_str(&body)?;
    if parsed.meta.status == 401 {
        return Err(ApiError::Unauthorized);
    }
    if parsed.meta.status >= 400 {
        return Err(ApiError::Http {
            status: parsed.meta.status as u16,
            body,
        });
    }
    Ok(parsed.data)
}

pub fn api_segment(content_type: &str) -> String {
    let mut chars = content_type.chars();
    match chars.next() {
        Some(c) => format!("{}{}", c.to_lowercase(), chars.as_str()),
        None => content_type.to_string(),
    }
}

fn detail_from_value(
    content_type: &str,
    id: &str,
    value: &Value,
    comments: CommentsPage,
) -> EntityDetail {
    EntityDetail {
        content_type: content_type.to_string(),
        id: id.to_string(),
        title: extract_title(value),
        description: extract_description(value),
        comments: comments.items,
        comments_has_more: comments.has_more,
        subscribed: if content_type == "Topic" {
            value
                .get("subscribed")
                .and_then(|v| v.as_bool())
                .unwrap_or(true)
        } else {
            true
        },
    }
}

fn extract_title(value: &Value) -> String {
    for key in ["name", "title", "subject", "hrName"] {
        if let Some(s) = value.get(key).and_then(json_string) {
            let t = s.trim();
            if !t.is_empty() {
                return t.to_string();
            }
        }
    }
    let first = value
        .get("firstName")
        .and_then(json_string)
        .unwrap_or_default();
    let last = value
        .get("lastName")
        .and_then(json_string)
        .unwrap_or_default();
    let full = format!("{first} {last}").trim().to_string();
    if !full.is_empty() {
        return full;
    }
    value
        .get("id")
        .map(|id| match id {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            _ => "—".into(),
        })
        .unwrap_or_else(|| "—".into())
}

/// Person/company display name — never falls back to bare id (link stubs look numeric).
fn extract_person_name(value: &Value) -> String {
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
    let full = [last.as_str(), first.as_str(), middle.as_str()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if !full.is_empty() {
        return full;
    }
    String::new()
}

fn extract_description(value: &Value) -> String {
    for key in [
        "textStatement",
        "statement",
        "description",
        "content",
        "text",
        "goals",
        "about",
    ] {
        if let Some(raw) = value.get(key).and_then(json_string) {
            let plain = strip_html(&raw);
            if !plain.trim().is_empty() {
                return plain;
            }
        }
    }
    String::new()
}

fn parse_comment(value: Value, name_by_owner: &HashMap<String, String>) -> Option<CommentItem> {
    let id = comment_id(&value)?;
    let text = value
        .get("content")
        .and_then(json_string)
        .map(|s| strip_html(&s))
        .unwrap_or_default();
    let mut author = value
        .get("owner")
        .map(extract_person_name)
        .unwrap_or_default();
    if author.is_empty() {
        if let Some(key) = value.get("owner").and_then(owner_ref_key) {
            author = name_by_owner.get(&key).cloned().unwrap_or_default();
        }
    }
    let time = value
        .get("timeCreated")
        .and_then(|v| {
            serde_json::from_value::<ApiDateTime>(v.clone())
                .ok()
                .map(|t| t.as_str().to_string())
                .or_else(|| json_string(v))
        })
        .unwrap_or_default();

    let attach_names = parse_attach_names(&value);
    let attaches_count = value
        .get("attachesCount")
        .and_then(|v| v.as_u64())
        .unwrap_or(attach_names.len() as u64)
        .max(attach_names.len() as u64);
    let likes_count = value
        .get("likesCount")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let views_count = interaction_count(&value, "read");

    Some(CommentItem {
        id,
        author,
        time,
        text,
        likes_count,
        views_count,
        attaches_count,
        attach_names,
    })
}

fn comment_id(value: &Value) -> Option<String> {
    match value.get("id")? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// Hollow row from `/comments` list — full payload is available via GET comment/{id}.
fn is_list_stub(value: &Value) -> bool {
    let content_empty = value
        .get("content")
        .and_then(json_string)
        .map(|s| strip_html(&s).trim().is_empty())
        .unwrap_or(true);
    let no_time = match value.get("timeCreated") {
        None | Some(Value::Null) => true,
        _ => false,
    };
    let no_owner = match value.get("owner") {
        None | Some(Value::Null) => true,
        _ => false,
    };
    content_empty && (no_time || no_owner)
}

fn is_blank_comment(c: &CommentItem) -> bool {
    c.text.trim().is_empty() && c.attaches_count == 0 && c.time.is_empty() && c.author.is_empty()
}

fn owner_cache_key(content_type: &str, id: &str) -> String {
    format!("{content_type}:{id}")
}

fn owner_ref_key(owner: &Value) -> Option<String> {
    let content_type = owner.get("contentType")?.as_str()?.to_string();
    let id = match owner.get("id")? {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return None,
    };
    Some(owner_cache_key(&content_type, &id))
}

fn collect_owner_names(raw: &[Value]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for item in raw {
        let Some(owner) = item.get("owner") else {
            continue;
        };
        let name = extract_person_name(owner);
        if name.is_empty() {
            continue;
        }
        if let Some(key) = owner_ref_key(owner) {
            map.insert(key, name);
        }
    }
    map
}

fn missing_owner_refs(
    raw: &[Value],
    name_by_owner: &HashMap<String, String>,
) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    let mut missing = Vec::new();
    for item in raw {
        let Some(owner) = item.get("owner") else {
            continue;
        };
        if !extract_person_name(owner).is_empty() {
            continue;
        }
        let Some(content_type) = owner.get("contentType").and_then(|v| v.as_str()) else {
            continue;
        };
        let id = match owner.get("id") {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => n.to_string(),
            _ => continue,
        };
        let key = owner_cache_key(content_type, &id);
        if name_by_owner.contains_key(&key) || !seen.insert(key) {
            continue;
        }
        missing.push((content_type.to_string(), id));
    }
    missing
}

/// Megaplan `interactionsCounters[]` entry with `action` + `count` (views use `"read"`).
fn interaction_count(value: &Value, action: &str) -> u64 {
    let Some(list) = value
        .get("interactionsCounters")
        .and_then(|v| v.as_array())
    else {
        return 0;
    };
    list.iter()
        .find(|c| c.get("action").and_then(|a| a.as_str()) == Some(action))
        .and_then(|c| c.get("count").and_then(|n| n.as_u64()))
        .unwrap_or(0)
}

fn parse_attach_names(value: &Value) -> Vec<String> {
    let Some(list) = value.get("attaches").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|item| {
            for key in ["name", "filename", "title", "path"] {
                if let Some(s) = item.get(key).and_then(json_string) {
                    let t = s.trim();
                    if !t.is_empty() {
                        if key == "path" {
                            return Some(
                                t.rsplit(['/', '\\'])
                                    .next()
                                    .unwrap_or(t)
                                    .to_string(),
                            );
                        }
                        return Some(t.to_string());
                    }
                }
            }
            None
        })
        .collect()
}

fn json_string(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}
