pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetUsersResponse {
    pub data: Vec<GetUsersResponseDataItem>,
    pub meta: GetUsersResponseMeta,
}
