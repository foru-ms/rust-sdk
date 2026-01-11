pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PostPostsIDReactionsResponse {
    pub data: PostPostsIDReactionsResponseData,
}
