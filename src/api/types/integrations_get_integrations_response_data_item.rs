pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetIntegrationsResponseDataItem {
    pub id: String,
    /// Integration type
    pub r#type: GetIntegrationsResponseDataItemType,
    /// Integration name
    pub name: String,
    /// Whether integration is active
    pub active: bool,
    /// Integration creation timestamp
    #[serde(rename = "createdAt")]
    pub created_at: String,
    /// Integration last update timestamp
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}
