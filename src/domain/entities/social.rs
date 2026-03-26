use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelationshipStatus {
    None,
    Friends,
    OutgoingRequest,
    IncomingRequest,
    Blocked,
    BlockedBy,
}

impl RelationshipStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Friends => "friends",
            Self::OutgoingRequest => "outgoing_request",
            Self::IncomingRequest => "incoming_request",
            Self::Blocked => "blocked",
            Self::BlockedBy => "blocked_by",
        }
    }
}

#[derive(Debug, Clone)]
pub struct FriendProfile {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub joined_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct FriendRequestPreview {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub requested_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct FriendRequestList {
    pub incoming: Vec<FriendRequestPreview>,
    pub outgoing: Vec<FriendRequestPreview>,
}

#[derive(Debug, Clone)]
pub struct FriendSearchResult {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub status: RelationshipStatus,
}
