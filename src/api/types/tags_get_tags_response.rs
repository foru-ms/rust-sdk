pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetTagsResponse {
    pub data: Vec<GetTagsResponseDataItem>,
    pub meta: GetTagsResponseMeta,
}
