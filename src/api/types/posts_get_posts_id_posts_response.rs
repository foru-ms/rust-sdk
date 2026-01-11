pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetPostsIDPostsResponse {
    pub data: GetPostsIDPostsResponseData,
}
