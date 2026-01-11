pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PatchThreadsIDResponseDataPollOptionsItem {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(rename = "extendedData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_data: Option<HashMap<String, serde_json::Value>>,
}
