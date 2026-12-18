pub mod auth;
pub mod chats;
pub mod client;
pub mod entity;
pub mod feed;
pub mod filters;
pub mod processes;
pub mod types;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("unauthorized")]
    Unauthorized,
    #[error("http {status}: {body}")]
    Http { status: u16, body: String },
    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}
