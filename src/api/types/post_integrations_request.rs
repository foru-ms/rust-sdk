pub use crate::prelude::*;

/// Request type for API operation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostIntegrationsRequest {
    /// Integration type (e.g. slack, discord)
    pub r#type: String,
    /// JSON configuration
    pub config: HashMap<String, serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}
