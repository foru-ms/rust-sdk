pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetSSOResponse {
    pub data: Vec<GetSSOResponseDataItem>,
    pub meta: GetSSOResponseMeta,
}
