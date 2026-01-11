pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PatchRolesIDResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<PatchRolesIDResponseData>,
}
