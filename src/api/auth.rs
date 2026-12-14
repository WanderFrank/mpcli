use reqwest::Client;

use super::types::TokenResponse;
use super::ApiError;

pub async fn login(
    client: &Client,
    host: &str,
    username: &str,
    password: &str,
) -> Result<TokenResponse, ApiError> {
    let url = format!("{}/api/v3/auth/access_token", normalize_host(host));
    let resp = client
        .post(&url)
        .form(&[
            ("grant_type", "password"),
            ("username", username),
            ("password", password),
        ])
        .send()
        .await?;

    let status = resp.status();
    let body = resp.text().await?;
    if !status.is_success() {
        return Err(ApiError::Http {
            status: status.as_u16(),
            body,
        });
    }
    parse_token_body(&body)
}

pub async fn refresh(
    client: &Client,
    host: &str,
    refresh_token: &str,
) -> Result<TokenResponse, ApiError> {
    let url = format!("{}/api/v3/auth/access_token", normalize_host(host));
    let resp = client
        .post(&url)
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
        ])
        .send()
        .await?;

    let status = resp.status();
    let body = resp.text().await?;
    if !status.is_success() {
        return Err(ApiError::Http {
            status: status.as_u16(),
            body,
        });
    }
    parse_token_body(&body)
}

fn parse_token_body(body: &str) -> Result<TokenResponse, ApiError> {
    // Auth endpoint may return either bare OAuth JSON or API v3 envelope.
    if let Ok(tok) = serde_json::from_str::<TokenResponse>(body) {
        return Ok(tok);
    }
    #[derive(serde::Deserialize)]
    struct Envelope {
        data: TokenResponse,
    }
    let env: Envelope = serde_json::from_str(body)?;
    Ok(env.data)
}

pub fn normalize_host(host: &str) -> String {
    let host = host.trim().trim_end_matches('/');
    if host.starts_with("http://") || host.starts_with("https://") {
        host.to_string()
    } else {
        format!("https://{host}")
    }
}
