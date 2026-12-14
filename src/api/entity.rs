use reqwest::Client;
use serde::Serialize;
use serde_json::Value;

use super::auth::normalize_host;
use super::types::{strip_html, ApiDateTime, ApiResponse};
use super::ApiError;
use crate::url::EntityRef;

#[derive(Debug, Clone)]
pub struct EntityDetail {
    pub content_type: String,
    pub id: String,
    pub title: String,
    pub description: String,
    pub comments: Vec<CommentItem>,
}

#[derive(Debug, Clone)]
pub struct CommentItem {
    #[allow(dead_code)]
    pub id: String,
    pub author: String,
    pub time: String,
    pub text: String,
    pub likes_count: u64,
    pub views_count: u64,
    pub attaches_count: u64,
    pub attach_names: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CommentsQuery {
    limit: u32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    fields: Vec<&'static str>,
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
            let comment = get_json(client, host, access_token, &api_segment("Comment"), &target.id).await?;
            if let Some(parent) = comment
                .get("subject")
                .and_then(EntityRef::from_json)
            {
                target = parent;
            } else {
                return Ok(detail_from_value("Comment", &target.id, &comment, Vec::new()));
            }
        }
    }

    let segment = api_segment(&target.content_type);
    let entity_json = get_json(client, host, access_token, &segment, &target.id).await?;
    let comments = fetch_comments(client, host, access_token, &segment, &target.id)
        .await
        .unwrap_or_default();

    Ok(detail_from_value(
        &target.content_type,
        &target.id,
        &entity_json,
        comments,
    ))
}

async fn fetch_comments(
    client: &Client,
    host: &str,
    access_token: &str,
    segment: &str,
    id: &str,
) -> Result<Vec<CommentItem>, ApiError> {
    let query = CommentsQuery {
        limit: 50,
        fields: vec![
            "attaches",
            "attachesCount",
            "content",
            "owner",
            "timeCreated",
            "likesCount",
            "interactionsCounters",
        ],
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

    Ok(parsed
        .data
        .into_iter()
        .filter(|v| v.get("contentType").and_then(|c| c.as_str()) == Some("Comment"))
        .filter_map(parse_comment)
        .collect())
}

async fn get_json(
    client: &Client,
    host: &str,
    access_token: &str,
    segment: &str,
    id: &str,
) -> Result<Value, ApiError> {
    let url = format!("{}/api/v3/{segment}/{id}", normalize_host(host));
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

fn api_segment(content_type: &str) -> String {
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
    comments: Vec<CommentItem>,
) -> EntityDetail {
    EntityDetail {
        content_type: content_type.to_string(),
        id: id.to_string(),
        title: extract_title(value),
        description: extract_description(value),
        comments,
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
    // Employee / contractor often use firstName + lastName
    let first = value.get("firstName").and_then(json_string).unwrap_or_default();
    let last = value.get("lastName").and_then(json_string).unwrap_or_default();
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

fn parse_comment(value: Value) -> Option<CommentItem> {
    let id = match value.get("id")? {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return None,
    };
    let text = value
        .get("content")
        .and_then(json_string)
        .map(|s| strip_html(&s))
        .unwrap_or_default();
    let author = value
        .get("owner")
        .map(extract_title)
        .unwrap_or_default();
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

/// Megaplan `interactionsCounters[]` entry with `action` + `count` (views use `"read"`).
fn interaction_count(value: &Value, action: &str) -> u64 {
    let Some(list) = value.get("interactionsCounters").and_then(|v| v.as_array()) else {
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
                        // path → basename if it looks like a path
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
