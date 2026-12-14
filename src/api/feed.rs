use reqwest::Client;
use serde::Serialize;

use super::auth::normalize_host;
use super::types::{ApiResponse, EntityLink, Notification, Pagination};
use super::ApiError;

#[derive(Debug, Clone)]
pub struct FeedPage {
    pub items: Vec<Notification>,
    pub pagination: Option<Pagination>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ActivityQuery<'a> {
    limit: u32,
    only_notifications: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    filter: Option<&'a EntityLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_after: Option<&'a EntityLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    q: Option<&'a str>,
}

pub async fn fetch_activity(
    client: &Client,
    host: &str,
    access_token: &str,
    limit: u32,
    filter: Option<&EntityLink>,
    page_after: Option<&EntityLink>,
    q: Option<&str>,
) -> Result<FeedPage, ApiError> {
    let query = ActivityQuery {
        limit,
        only_notifications: true,
        filter,
        page_after,
        q: q.filter(|s| !s.is_empty()),
    };
    let encoded = urlencoding_json(&query)?;
    let url = format!(
        "{}/api/v3/notification/activity?{encoded}",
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

    let parsed: ApiResponse<Vec<Notification>> = serde_json::from_str(&body)?;
    if parsed.meta.status == 401 {
        return Err(ApiError::Unauthorized);
    }
    if parsed.meta.status >= 400 {
        return Err(ApiError::Http {
            status: parsed.meta.status as u16,
            body,
        });
    }

    Ok(FeedPage {
        items: parsed.data,
        pagination: parsed.meta.pagination,
    })
}

fn urlencoding_json<T: Serialize>(value: &T) -> Result<String, ApiError> {
    let raw = serde_json::to_string(value)?;
    Ok(urlencoding::encode(&raw).into_owned())
}
