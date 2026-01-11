pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TagUpdate {
    /// Tag name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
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
