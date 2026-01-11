pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetThreadsResponseDataItem {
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
    pub poll: Option<GetThreadsResponseDataItemPoll>,
    pub id: String,
    /// URL-friendly identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// Whether thread is locked
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    /// Whether thread is pinned
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
    /// View count
    pub views: i64,
    /// Number of posts/replies
    #[serde(rename = "postsCount")]
    pub posts_count: i64,
    /// Timestamp of the last post
    #[serde(rename = "lastPostAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_post_at: Option<String>,
    /// Custom metadata
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}
