pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetReportsResponse {
    pub data: Vec<GetReportsResponseDataItem>,
    pub meta: GetReportsResponseMeta,
}
