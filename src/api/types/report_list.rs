pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReportList {
    /// Items per page (max 75)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<f64>,
    /// Cursor for pagination
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Filter by status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Filter by reporter ID
    #[serde(rename = "reporterId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reporter_id: Option<String>,
    /// Filter by reported user ID
    #[serde(rename = "reportedId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_id: Option<String>,
}
