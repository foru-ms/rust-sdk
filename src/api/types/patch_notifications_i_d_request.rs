pub use crate::prelude::*;

/// Request type for API operation
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PatchNotificationsIDRequest {
    /// Notification status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PatchNotificationsIDRequestStatus>,
    /// Update extended data
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
}
