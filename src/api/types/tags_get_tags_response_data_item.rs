pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetTagsResponseDataItem {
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
    pub id: String,
    /// Tag creation timestamp
    #[serde(rename = "createdAt")]
    pub created_at: String,
    /// Tag last update timestamp
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}
