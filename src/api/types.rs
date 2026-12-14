use serde::de::{self, Deserializer, Visitor};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Deserialize)]
pub struct ApiResponse<T> {
    pub meta: ApiMeta,
    #[serde(default)]
    pub data: T,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ApiMeta {
    pub status: i64,
    #[serde(default)]
    pub pagination: Option<Pagination>,
    #[serde(default)]
    #[allow(dead_code)]
    pub errors: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pagination {
    #[serde(default)]
    #[allow(dead_code)]
    pub count: Option<u64>,
    #[serde(default)]
    pub has_more_next: Option<bool>,
    #[serde(default)]
    #[allow(dead_code)]
    pub has_more_prev: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityLink {
    pub content_type: String,
    #[serde(deserialize_with = "deserialize_id")]
    pub id: String,
}

impl EntityLink {
    pub fn notification_filter(id: impl Into<String>) -> Self {
        Self {
            content_type: "NotificationFilter".to_string(),
            id: id.into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationFilter {
    #[serde(deserialize_with = "deserialize_id")]
    pub id: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub content_type: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub system_name: Option<String>,
    #[serde(default)]
    pub count: Option<u64>,
}

impl NotificationFilter {
    pub fn display_title(&self) -> String {
        self.title
            .as_deref()
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| self.system_name.as_deref().unwrap_or(self.id.as_str()))
            .to_string()
    }
}

/// Megaplan DateTime: `{"contentType":"DateTime","value":"<RFC3339>"}` (or a bare string).
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum ApiDateTime {
    Object {
        #[serde(rename = "contentType")]
        #[allow(dead_code)]
        content_type: String,
        value: String,
    },
    String(String),
}

impl ApiDateTime {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Object { value, .. } => value,
            Self::String(s) => s,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    #[serde(deserialize_with = "deserialize_id")]
    pub id: String,
    #[serde(default)]
    pub content_type: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub time: Option<ApiDateTime>,
    #[serde(default)]
    pub sender: Option<Sender>,
    #[serde(default)]
    #[allow(dead_code)]
    pub r#type: Option<NotificationType>,
    #[serde(default)]
    pub is_active: Option<bool>,
    #[serde(default)]
    #[allow(dead_code)]
    pub size: Option<u64>,
    #[serde(default)]
    #[allow(dead_code)]
    pub is_mention: Option<bool>,
    #[serde(default)]
    #[allow(dead_code)]
    pub is_history_log: Option<bool>,
    #[serde(default)]
    pub subject: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sender {
    #[serde(default)]
    #[allow(dead_code)]
    pub content_type: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_id")]
    #[allow(dead_code)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub first_name: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
pub struct NotificationType {
    #[serde(default, deserialize_with = "deserialize_optional_id")]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

fn deserialize_id<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    struct IdVisitor;
    impl<'de> Visitor<'de> for IdVisitor {
        type Value = String;

        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("string or number id")
        }

        fn visit_str<E: de::Error>(self, v: &str) -> Result<String, E> {
            Ok(v.to_string())
        }

        fn visit_string<E: de::Error>(self, v: String) -> Result<String, E> {
            Ok(v)
        }

        fn visit_i64<E: de::Error>(self, v: i64) -> Result<String, E> {
            Ok(v.to_string())
        }

        fn visit_u64<E: de::Error>(self, v: u64) -> Result<String, E> {
            Ok(v.to_string())
        }
    }
    deserializer.deserialize_any(IdVisitor)
}

fn deserialize_optional_id<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Raw {
        Str(String),
        Num(i64),
        UNum(u64),
        Null,
    }
    Ok(match Raw::deserialize(deserializer)? {
        Raw::Str(s) => Some(s),
        Raw::Num(n) => Some(n.to_string()),
        Raw::UNum(n) => Some(n.to_string()),
        Raw::Null => None,
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    pub expires_in: Option<u64>,
    #[serde(default)]
    #[allow(dead_code)]
    pub token_type: Option<String>,
}

impl Notification {
    pub fn link(&self) -> EntityLink {
        EntityLink {
            content_type: self
                .content_type
                .clone()
                .unwrap_or_else(|| "Notification".to_string()),
            id: self.id.clone(),
        }
    }

    pub fn sender_name(&self) -> String {
        let Some(sender) = &self.sender else {
            return String::new();
        };
        if let Some(name) = &sender.name {
            if !name.is_empty() {
                return name.clone();
            }
        }
        let first = sender.first_name.as_deref().unwrap_or("");
        let last = sender.last_name.as_deref().unwrap_or("");
        format!("{first} {last}").trim().to_string()
    }

    pub fn plain_content(&self) -> String {
        let raw = self.content.as_deref().unwrap_or("");
        strip_html(raw)
    }

    pub fn is_unread(&self) -> bool {
        self.is_active.unwrap_or(false)
    }
}

pub fn strip_html(input: &str) -> String {
    let replaced = input
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");
    let text = html2text::from_read(replaced.as_bytes(), 200).unwrap_or_else(|_| replaced.clone());
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_notification_fixture() {
        let json = r#"{
            "meta": {"status": 200, "pagination": {"count": 1, "hasMoreNext": false}},
            "data": [{
                "contentType": "Notification",
                "id": 42,
                "content": "<b>Иван</b> написал комментарий&nbsp;к задаче",
                "time": {"contentType": "DateTime", "value": "2026-03-14T09:00:00+00:00"},
                "isActive": true,
                "sender": {"contentType": "Employee", "id": 1, "name": "Иван Петров"},
                "type": {"contentType": "NotificationType", "id": "comment", "name": "Comment"}
            }]
        }"#;
        let resp: ApiResponse<Vec<Notification>> = serde_json::from_str(json).unwrap();
        assert_eq!(resp.meta.status, 200);
        assert_eq!(resp.data.len(), 1);
        assert_eq!(resp.data[0].id, "42");
        assert_eq!(
            resp.data[0].time.as_ref().map(ApiDateTime::as_str),
            Some("2026-03-14T09:00:00+00:00")
        );
        assert!(resp.data[0].is_unread());
        assert_eq!(resp.data[0].sender_name(), "Иван Петров");
        let plain = resp.data[0].plain_content();
        assert!(plain.contains("Иван"));
        assert!(plain.contains("комментарий"));
        assert!(!plain.contains("<b>"));
    }

    #[test]
    fn parses_token_response() {
        let json = r#"{
            "access_token": "abc",
            "refresh_token": "def",
            "expires_in": 3600,
            "token_type": "bearer"
        }"#;
        let tok: TokenResponse = serde_json::from_str(json).unwrap();
        assert_eq!(tok.access_token, "abc");
        assert_eq!(tok.refresh_token.as_deref(), Some("def"));
    }

    #[test]
    fn parses_notification_filter() {
        let json = r#"{
            "meta": {"status": 200},
            "data": [
                {"contentType": "NotificationFilter", "id": "all", "title": "Лента активности"},
                {"contentType": "NotificationFilter", "id": 12, "title": "Моя активность", "count": 3}
            ]
        }"#;
        let resp: ApiResponse<Vec<NotificationFilter>> = serde_json::from_str(json).unwrap();
        assert_eq!(resp.data.len(), 2);
        assert_eq!(resp.data[0].id, "all");
        assert_eq!(resp.data[0].display_title(), "Лента активности");
        assert_eq!(resp.data[1].id, "12");
        assert_eq!(resp.data[1].count, Some(3));
    }
}
