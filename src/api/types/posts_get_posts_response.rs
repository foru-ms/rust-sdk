pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetPostsResponse {
    pub data: Vec<GetPostsResponseDataItem>,
    pub meta: GetPostsResponseMeta,
}
