pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PostAuthForgotPasswordResponse {
    pub message: String,
    #[serde(rename = "resetToken")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_token: Option<String>,
}
