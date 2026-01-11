pub use crate::prelude::*;

/// Request type for API operation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PostWebhooksRequest {
    /// Webhook name
    pub name: String,
    /// Target URL
    pub url: String,
    /// List of event types (e.g. post.created)
    pub events: Vec<String>,
    /// Secret for signature verification (auto-generated if missing)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
}
