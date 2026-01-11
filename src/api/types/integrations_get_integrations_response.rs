pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetIntegrationsResponse {
    pub data: Vec<GetIntegrationsResponseDataItem>,
    pub meta: GetIntegrationsResponseMeta,
}
