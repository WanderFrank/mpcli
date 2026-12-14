use serde_json::Value;

use crate::api::types::Notification;
use crate::api::auth::normalize_host;

/// Entity referenced by a notification (usually `subject`).
#[derive(Debug, Clone)]
pub struct EntityRef {
    pub content_type: String,
    pub id: String,
    /// Nested subject (e.g. Comment → Task).
    pub subject: Option<Box<EntityRef>>,
}

impl EntityRef {
    pub fn from_json(value: &Value) -> Option<Self> {
        let obj = value.as_object()?;
        let content_type = obj.get("contentType")?.as_str()?.to_string();
        let id = match obj.get("id")? {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            _ => return None,
        };
        let subject = obj
            .get("subject")
            .and_then(Self::from_json)
            .map(Box::new);
        Some(Self {
            content_type,
            id,
            subject,
        })
    }
}

impl Notification {
    pub fn subject_ref(&self) -> Option<EntityRef> {
        self.subject.as_ref().and_then(EntityRef::from_json)
    }

    pub fn browser_url(&self, host: &str, filter_id: &str) -> Option<String> {
        let host = normalize_host(host);
        if let Some(subject) = self.subject_ref() {
            if let Some(path) = entity_path(&subject) {
                return Some(format!("{host}{path}"));
            }
            // Unknown type: open inside notifications UI with the subject card.
            return Some(format!(
                "{host}/notifications/filter/{filter_id}/{}/{}",
                subject.content_type, subject.id
            ));
        }
        // No subject — open the notification itself in the feed UI.
        Some(format!(
            "{host}/notifications/filter/{filter_id}/Notification/{}",
            self.id
        ))
    }
}

/// Browser URL for an entity, mirroring Megaplan `generateUrlByEntity`.
pub fn entity_browser_url(host: &str, entity: &EntityRef) -> Option<String> {
    let host = normalize_host(host);
    entity_path(entity).map(|path| format!("{host}{path}"))
}

/// Relative path mirroring Megaplan `generateUrlByEntity` for common types.
fn entity_path(entity: &EntityRef) -> Option<String> {
    let ct = entity.content_type.as_str();
    let id = entity.id.as_str();

    let path = match ct {
        "Task" | "Project" => Some(format!("/{}/{id}/card/", ct.to_lowercase())),
        "Todo" => Some(format!("/event/{id}/card/")),
        "Topic" => Some(format!("/discuss/chat/{id}/")),
        "Deal" | "Invoice" => {
            Some(format!("/{}s/{id}/card/", ct.to_lowercase()))
        }
        "Employee" => Some(format!("/staff/{id}/card/")),
        "ContractorCompany" | "ContractorHuman" => Some(format!("/crm/{id}/card/")),
        "Doc" => Some(format!(
            "/docs/filter/all?parentFolder=null&preview={id}"
        )),
        "DocFolder" => Some(format!(
            "/docs/filter/all?parentFolder={id}"
        )),
        "Report" => Some(format!("/report/{id}/card/")),
        "Offer" | "OfferRow" => Some(format!("/offers/{id}/card/")),
        "Message" => Some(format!("/discuss/mail/{id}")),
        "Program" => Some(format!("/logic/program/{id}/card")),
        "Consignment" => Some(format!("/consignments/{id}/card")),
        "Warehouse" => Some(format!("/warehouse/{id}/card/")),
        "KnowledgeBase" => Some(format!("/knowledge/{id}")),
        "Element" => Some(format!("/workspaces/{id}")),
        "Vacation" => Some(format!("/vacation/{id}/card/")),
        "Comment" => {
            let Some(parent) = entity.subject.as_deref() else {
                return None;
            };
            let Some(mut parent_path) = entity_path(parent) else {
                return None;
            };
            // Megaplan uses `#c{id}` for comment anchors.
            if parent_path.contains('#') {
                parent_path.push_str(&format!("c{id}"));
            } else {
                parent_path.push_str(&format!("#c{id}"));
            }
            Some(parent_path)
        }
        _ => None,
    };

    path
}

pub fn open_in_browser(url: &str) -> Result<(), String> {
    open::that(url).map_err(|e| format!("Не удалось открыть браузер: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn builds_topic_url() {
        let entity = EntityRef {
            content_type: "Topic".into(),
            id: "42".into(),
            subject: None,
        };
        assert_eq!(
            entity_browser_url("https://demo.megaplan.ru", &entity).as_deref(),
            Some("https://demo.megaplan.ru/discuss/chat/42/")
        );
    }

    #[test]
    fn builds_task_url() {
        let n = Notification {
            id: "1".into(),
            content_type: Some("Notification".into()),
            content: None,
            time: None,
            sender: None,
            r#type: None,
            is_active: None,
            size: None,
            is_mention: None,
            is_history_log: None,
            subject: Some(json!({"contentType": "Task", "id": 99})),
        };
        assert_eq!(
            n.browser_url("https://demo.megaplan.ru", "all").as_deref(),
            Some("https://demo.megaplan.ru/task/99/card/")
        );
    }

    #[test]
    fn builds_comment_url_with_parent() {
        let n = Notification {
            id: "1".into(),
            content_type: Some("Notification".into()),
            content: None,
            time: None,
            sender: None,
            r#type: None,
            is_active: None,
            size: None,
            is_mention: None,
            is_history_log: None,
            subject: Some(json!({
                "contentType": "Comment",
                "id": "7",
                "subject": {"contentType": "Task", "id": "5"}
            })),
        };
        assert_eq!(
            n.browser_url("demo.megaplan.ru", "unread").as_deref(),
            Some("https://demo.megaplan.ru/task/5/card/#c7")
        );
    }

    #[test]
    fn falls_back_without_subject() {
        let n = Notification {
            id: "42".into(),
            content_type: Some("Notification".into()),
            content: None,
            time: None,
            sender: None,
            r#type: None,
            is_active: None,
            size: None,
            is_mention: None,
            is_history_log: None,
            subject: None,
        };
        assert_eq!(
            n.browser_url("https://x.megaplan.ru", "all").as_deref(),
            Some("https://x.megaplan.ru/notifications/filter/all/Notification/42")
        );
    }
}
