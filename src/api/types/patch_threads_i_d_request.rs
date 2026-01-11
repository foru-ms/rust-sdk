pub use crate::prelude::*;

/// Request type for API operation
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PatchThreadsIDRequest {
    /// New title
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// New content
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Lock/unlock thread
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    /// Pin/unpin thread
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
    /// Update tags by slug, name, or ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Update extended data
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
}
