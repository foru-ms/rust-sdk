pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostNotificationsResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<PostNotificationsResponseData>,
}
