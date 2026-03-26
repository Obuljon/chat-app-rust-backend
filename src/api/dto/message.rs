use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::entities::message::{Message, MessageRole};

#[derive(Debug, Deserialize, Validate)]
pub struct CreateMessageDto {
    #[validate(length(min = 1, max = 4000))]
    pub content: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateMessageWithConversationDto {
    pub conversation_id: Uuid,
    #[validate(length(min = 1, max = 4000))]
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct MessageDto {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub role: MessageRole,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

impl From<Message> for MessageDto {
    fn from(message: Message) -> Self {
        Self {
            id: message.id,
            conversation_id: message.conversation_id,
            role: message.role,
            content: message.content,
            created_at: message.created_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ListMessagesQuery {
    pub cursor: Option<Uuid>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct MessageListResponse {
    pub items: Vec<MessageDto>,
    pub next_cursor: Option<Uuid>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_content() {
        let dto = CreateMessageDto {
            content: "".to_string(),
        };
        assert!(dto.validate().is_err());
    }

    #[test]
    fn rejects_too_long_content() {
        let dto = CreateMessageDto {
            content: "a".repeat(4001),
        };
        assert!(dto.validate().is_err());
    }

    #[test]
    fn accepts_valid_content() {
        let dto = CreateMessageDto {
            content: "hello".to_string(),
        };
        assert!(dto.validate().is_ok());
    }
}
