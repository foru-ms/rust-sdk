pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetTagsIDSubscribersResponse {
    pub data: GetTagsIDSubscribersResponseData,
}
