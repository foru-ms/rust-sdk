pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetRolesResponseDataItem {
    /// Role name
    pub name: String,
    /// Role slug (unique identifier)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// Role description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Role color hex
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Extended data
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
    pub id: String,
    /// Role creation timestamp
    #[serde(rename = "createdAt")]
    pub created_at: String,
    /// Role last update timestamp
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}
