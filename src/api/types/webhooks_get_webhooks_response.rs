pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetWebhooksResponse {
    pub data: Vec<GetWebhooksResponseDataItem>,
    pub meta: GetWebhooksResponseMeta,
}
