pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetNotificationsResponseDataItem {
    pub id: String,
    /// Recipient user ID
    #[serde(rename = "userId")]
    pub user_id: String,
    /// User ID who triggered the notification
    #[serde(rename = "notifierId")]
    pub notifier_id: String,
    /// Notification type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Notification text content
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Notification status (read, unread, dismissed, archived)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Related thread ID
    #[serde(rename = "threadId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
    /// Related post ID
    #[serde(rename = "postId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_id: Option<String>,
    /// Related private message ID
    #[serde(rename = "privateMessageId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_message_id: Option<String>,
    /// Additional notification data
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
    /// Notification creation timestamp
    #[serde(rename = "createdAt")]
    pub created_at: String,
    /// Notification last update timestamp
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}
