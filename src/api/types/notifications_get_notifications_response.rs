pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetNotificationsResponse {
    pub data: Vec<GetNotificationsResponseDataItem>,
    pub meta: GetNotificationsResponseMeta,
}
