pub use crate::prelude::*;

/// Request type for API operation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostPrivateMessagesIDRepliesRequest {
    /// Recipient User ID
    #[serde(rename = "recipientId")]
    pub recipient_id: String,
    /// Sender user ID (required for API key auth, ignored for JWT auth)
    #[serde(rename = "senderId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<String>,
    /// Message title (optional for replies)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Message content
    pub body: String,
    /// Parent Message ID (for replies)
    #[serde(rename = "parentId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    /// Extended data
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
}
