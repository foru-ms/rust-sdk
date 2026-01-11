pub use crate::prelude::*;

/// Query parameters for listWebhookDeliveries
///
/// Request type for the ListWebhookDeliveriesQueryRequest operation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListWebhookDeliveriesQueryRequest {
    /// Pagination cursor
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Items per page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}
