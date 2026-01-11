pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NotificationUpdate {
    /// Notification status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<NotificationUpdateStatus>,
    /// Update extended data
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
}
