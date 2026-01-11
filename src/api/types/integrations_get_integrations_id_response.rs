pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetIntegrationsIDResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GetIntegrationsIDResponseData>,
}
