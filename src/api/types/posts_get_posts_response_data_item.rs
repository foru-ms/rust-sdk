pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetPostsResponseDataItem {
    /// Thread ID to post in
    #[serde(rename = "threadId")]
    pub thread_id: String,
    /// Post content (Markdown supported)
    pub body: String,
    /// Author user ID (required for API key auth, ignored for JWT auth)
    #[serde(rename = "userId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Parent post ID for threading
    #[serde(rename = "parentId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
    pub id: String,
    /// Nesting level for threaded replies
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<i64>,
    /// Post creation timestamp
    #[serde(rename = "createdAt")]
    pub created_at: String,
    /// Post last update timestamp
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}
