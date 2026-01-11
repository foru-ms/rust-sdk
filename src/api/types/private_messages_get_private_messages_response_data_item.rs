pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetPrivateMessagesResponseDataItem {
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
    pub id: String,
    /// Message status (sent, delivered, read, archived)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Message sent timestamp
    #[serde(rename = "createdAt")]
    pub created_at: String,
    /// Message last update timestamp
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}
