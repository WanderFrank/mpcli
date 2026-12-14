use reqwest::Client;
use serde::Serialize;

use super::auth::normalize_host;
use super::types::{ApiResponse, NotificationFilter};
use super::ApiError;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FilterListQuery {
    limit: u32,
}

pub async fn fetch_filters(
    client: &Client,
    host: &str,
    access_token: &str,
) -> Result<Vec<NotificationFilter>, ApiError> {
    let query = FilterListQuery { limit: 200 };
    let encoded = urlencoding::encode(&serde_json::to_string(&query)?).into_owned();
    let url = format!(
        "{}/api/v3/notificationFilter?{encoded}",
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

    let parsed: ApiResponse<Vec<NotificationFilter>> = serde_json::from_str(&body)?;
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
