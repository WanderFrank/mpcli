use reqwest::Client;

use crate::config::Config;

use super::auth::{self, normalize_host};
use super::chats::{self, ChatsPage};
use super::entity::{self, CommentsPage, EntityDetail};
use super::feed::{self, FeedPage};
use super::filters;
use super::types::{EntityLink, NotificationFilter};
use super::ApiError;
use crate::url::EntityRef;

#[derive(Clone)]
pub struct MegaplanClient {
    http: Client,
}

impl MegaplanClient {
    pub fn new() -> Result<Self, ApiError> {
        let http = Client::builder()
            .user_agent(concat!("mpcli/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Self { http })
    }

    pub async fn login(
        &self,
        host: &str,
        username: &str,
        password: &str,
        previous: &Config,
    ) -> Result<Config, ApiError> {
        let tokens = auth::login(&self.http, host, username, password).await?;
        Ok(Config {
            host: normalize_host(host),
            access_token: tokens.access_token,
            refresh_token: tokens.refresh_token.unwrap_or_default(),
            filter_id: if previous.filter_id.is_empty() {
                "all".into()
            } else {
                previous.filter_id.clone()
            },
            feed_layout: previous.feed_layout,
            color_theme: previous.color_theme,
            refresh_interval: previous.refresh_interval,
        })
    }

    pub async fn refresh_config(&self, cfg: &Config) -> Result<Config, ApiError> {
        if cfg.refresh_token.is_empty() {
            return Err(ApiError::Unauthorized);
        }
        let tokens = auth::refresh(&self.http, &cfg.host, &cfg.refresh_token).await?;
        Ok(Config {
            host: cfg.host.clone(),
            access_token: tokens.access_token,
            refresh_token: tokens
                .refresh_token
                .unwrap_or_else(|| cfg.refresh_token.clone()),
            filter_id: cfg.filter_id.clone(),
            feed_layout: cfg.feed_layout,
            color_theme: cfg.color_theme,
            refresh_interval: cfg.refresh_interval,
        })
    }

    pub async fn filters(
        &self,
        cfg: &Config,
    ) -> Result<(Vec<NotificationFilter>, Option<Config>), ApiError> {
        match filters::fetch_filters(&self.http, &cfg.host, &cfg.access_token).await {
            Ok(list) => Ok((list, None)),
            Err(ApiError::Unauthorized) => {
                let refreshed = self.refresh_config(cfg).await?;
                let list =
                    filters::fetch_filters(&self.http, &refreshed.host, &refreshed.access_token)
                        .await?;
                Ok((list, Some(refreshed)))
            }
            Err(e) => Err(e),
        }
    }

    pub async fn activity(
        &self,
        cfg: &Config,
        limit: u32,
        page_after: Option<&EntityLink>,
        q: Option<&str>,
    ) -> Result<(FeedPage, Option<Config>), ApiError> {
        let filter = activity_filter(cfg);
        match feed::fetch_activity(
            &self.http,
            &cfg.host,
            &cfg.access_token,
            limit,
            filter.as_ref(),
            page_after,
            q,
        )
        .await
        {
            Ok(page) => Ok((page, None)),
            Err(ApiError::Unauthorized) => {
                let refreshed = self.refresh_config(cfg).await?;
                let filter = activity_filter(&refreshed);
                let page = feed::fetch_activity(
                    &self.http,
                    &refreshed.host,
                    &refreshed.access_token,
                    limit,
                    filter.as_ref(),
                    page_after,
                    q,
                )
                .await?;
                Ok((page, Some(refreshed)))
            }
            Err(e) => Err(e),
        }
    }

    pub async fn entity_detail(
        &self,
        cfg: &Config,
        entity: &EntityRef,
    ) -> Result<(EntityDetail, Option<Config>), ApiError> {
        match entity::fetch_entity_detail(&self.http, &cfg.host, &cfg.access_token, entity).await {
            Ok(detail) => Ok((detail, None)),
            Err(ApiError::Unauthorized) => {
                let refreshed = self.refresh_config(cfg).await?;
                let detail = entity::fetch_entity_detail(
                    &self.http,
                    &refreshed.host,
                    &refreshed.access_token,
                    entity,
                )
                .await?;
                Ok((detail, Some(refreshed)))
            }
            Err(e) => Err(e),
        }
    }

    pub async fn entity_comments(
        &self,
        cfg: &Config,
        content_type: &str,
        id: &str,
        page_after: Option<&EntityLink>,
    ) -> Result<(CommentsPage, Option<Config>), ApiError> {
        let segment = entity::api_segment(content_type);
        match entity::fetch_comments(
            &self.http,
            &cfg.host,
            &cfg.access_token,
            &segment,
            id,
            page_after,
        )
        .await
        {
            Ok(page) => Ok((page, None)),
            Err(ApiError::Unauthorized) => {
                let refreshed = self.refresh_config(cfg).await?;
                let page = entity::fetch_comments(
                    &self.http,
                    &refreshed.host,
                    &refreshed.access_token,
                    &segment,
                    id,
                    page_after,
                )
                .await?;
                Ok((page, Some(refreshed)))
            }
            Err(e) => Err(e),
        }
    }

    pub async fn chats(
        &self,
        cfg: &Config,
        limit: u32,
        page_after: Option<&EntityLink>,
    ) -> Result<(ChatsPage, Option<Config>), ApiError> {
        match chats::fetch_chats(
            &self.http,
            &cfg.host,
            &cfg.access_token,
            limit,
            page_after,
        )
        .await
        {
            Ok(page) => Ok((page, None)),
            Err(ApiError::Unauthorized) => {
                let refreshed = self.refresh_config(cfg).await?;
                let page = chats::fetch_chats(
                    &self.http,
                    &refreshed.host,
                    &refreshed.access_token,
                    limit,
                    page_after,
                )
                .await?;
                Ok((page, Some(refreshed)))
            }
            Err(e) => Err(e),
        }
    }
}

fn activity_filter(cfg: &Config) -> Option<EntityLink> {
    if cfg.filter_id.is_empty() {
        None
    } else {
        Some(EntityLink::notification_filter(&cfg.filter_id))
    }
}
