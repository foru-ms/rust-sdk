pub use crate::prelude::*;

/// Request type for API operation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostThreadsRequest {
    /// Thread title
    pub title: String,
    /// Thread content (Markdown supported)
    pub body: String,
    /// Author user ID (required for API key auth, ignored for JWT auth)
    #[serde(rename = "userId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// List of tag slugs, names, or IDs to attach
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Poll data
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poll: Option<PostThreadsRequestPoll>,
}
