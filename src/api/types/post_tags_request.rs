pub use crate::prelude::*;

/// Request type for API operation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostTagsRequest {
    /// Tag name
    pub name: String,
    /// Tag slug (unique identifier)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// Tag description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Hex color code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Extended data
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
}
