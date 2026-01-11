pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetPrivateMessagesResponse {
    pub data: Vec<GetPrivateMessagesResponseDataItem>,
    pub meta: GetPrivateMessagesResponseMeta,
}
