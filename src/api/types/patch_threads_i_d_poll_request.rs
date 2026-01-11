pub use crate::prelude::*;

/// Request type for API operation
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PatchThreadsIDPollRequest {
    /// Poll question/title
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Close the poll
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed: Option<bool>,
    /// Optional expiration time
    #[serde(rename = "expiresAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub expires_at: Option<DateTime<FixedOffset>>,
    /// Additional custom data
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
}
