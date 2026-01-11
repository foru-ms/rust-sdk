pub use crate::prelude::*;

/// Request type for API operation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PostReportsRequest {
    /// Report type (e.g. spam, abuse)
    pub r#type: String,
    /// Reason for reporting
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Reporter user ID (required for API key auth, ignored for JWT auth)
    #[serde(rename = "userId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// ID of user being reported
    #[serde(rename = "reportedId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_id: Option<String>,
    /// ID of thread being reported
    #[serde(rename = "threadId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
    /// ID of post being reported
    #[serde(rename = "postId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_id: Option<String>,
    /// ID of private message being reported
    #[serde(rename = "privateMessageId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_message_id: Option<String>,
}
