pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PrivateMessageList {
    /// Items per page (max 75)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<f64>,
    /// Cursor for pagination
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Search query (title or body)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
}
