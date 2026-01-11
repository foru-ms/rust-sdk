pub use crate::prelude::*;

/// Request type for API operation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PostAuthLoginRequest {
    /// Username or Email
    pub login: String,
    /// Password
    pub password: String,
}
