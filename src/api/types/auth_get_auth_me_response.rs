pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetAuthMeResponse {
    pub id: String,
    pub username: String,
}
