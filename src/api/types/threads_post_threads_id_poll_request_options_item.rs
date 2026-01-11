pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostThreadsIDPollRequestOptionsItem {
    /// Option text
    pub title: String,
    /// Optional color for display
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Additional custom data
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
}
