pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PatchUsersIDResponseData {
    pub id: String,
    pub username: String,
    /// Display name
    #[serde(rename = "displayName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// User bio
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
    /// Forum signature
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// User website URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Total posts by user
    #[serde(rename = "postsCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posts_count: Option<i64>,
    /// Total threads by user
    #[serde(rename = "threadsCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threads_count: Option<i64>,
    /// Online status
    #[serde(rename = "isOnline")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_online: Option<bool>,
    /// Last activity timestamp
    #[serde(rename = "lastSeenAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen_at: Option<String>,
    /// User roles
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<PatchUsersIDResponseDataRolesItem>>,
    /// Custom user data
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
    /// Account creation timestamp
    #[serde(rename = "createdAt")]
    pub created_at: String,
    /// Profile last update timestamp
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}
