pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetWebhooksResponseDataItem {
    pub id: String,
    /// Webhook name
    pub name: String,
    /// Webhook endpoint URL
    pub url: String,
    /// Event types to trigger on
    pub events: Vec<String>,
    /// Whether webhook is active
    pub active: bool,
    /// Last trigger timestamp
    #[serde(rename = "lastTriggered")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_triggered: Option<String>,
    /// Consecutive failure count
    #[serde(rename = "failureCount")]
    pub failure_count: i64,
    /// Webhook creation timestamp
    #[serde(rename = "createdAt")]
    pub created_at: String,
    /// Webhook last update timestamp
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}
