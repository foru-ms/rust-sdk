pub use crate::prelude::*;

/// Request type for API operation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PostAuthResetPasswordRequest {
    /// New Password (min 8 chars)
    pub password: String,
    /// Old Password (for change password)
    #[serde(rename = "oldPassword")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_password: Option<String>,
    /// Email (required if using oldPassword)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Reset Token
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}
