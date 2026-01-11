pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IntegrationUpdate {
    /// Integration name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// JSON configuration (merged with existing)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<HashMap<String, serde_json::Value>>,
    /// Enable/disable integration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}
