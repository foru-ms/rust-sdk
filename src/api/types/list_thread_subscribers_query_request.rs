pub use crate::prelude::*;

/// Query parameters for listThreadSubscribers
///
/// Request type for the ListThreadSubscribersQueryRequest operation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListThreadSubscribersQueryRequest {
    /// Pagination cursor
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Items per page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}
