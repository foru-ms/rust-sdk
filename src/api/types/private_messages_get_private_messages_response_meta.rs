pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetPrivateMessagesResponseMeta {
    pub total: i64,
    pub page: i64,
    pub limit: i64,
}
