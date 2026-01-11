pub use crate::prelude::*;

/// Request type for API operation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostNotificationsRequest {
    /// Target user ID to receive notification (maps to userId)
    #[serde(rename = "userId")]
    pub user_id: String,
    /// User ID who triggered the notification (optional, defaults to authenticated user)
    #[serde(rename = "notifierId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notifier_id: Option<String>,
    /// Notification type (e.g. mention, reply, follow)
    pub r#type: String,
    /// Notification text content
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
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
    /// Initial notification status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PostNotificationsRequestStatus>,
    /// Additional notification data
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
}
