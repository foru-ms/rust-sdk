pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetThreadsResponse {
    pub data: Vec<GetThreadsResponseDataItem>,
    pub meta: GetThreadsResponseMeta,
}
