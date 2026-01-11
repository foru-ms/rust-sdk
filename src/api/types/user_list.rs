pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserList {
    /// Items per page (max 75)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<f64>,
    /// Cursor for pagination
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Search by username or display name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// Sort by creation date
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<UserListSort>,
}
