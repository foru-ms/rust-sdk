pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetRolesResponse {
    pub data: Vec<GetRolesResponseDataItem>,
    pub meta: GetRolesResponseMeta,
}
