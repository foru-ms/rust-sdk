pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetSsoIdResponseData {
    pub id: String,
    /// SSO provider type
    pub provider: GetSsoIdResponseDataProvider,
    /// Email domain for this provider
    pub domain: String,
    /// Whether SSO is active
    pub active: bool,
    /// SSO configuration creation timestamp
    #[serde(rename = "createdAt")]
    pub created_at: String,
    /// SSO configuration last update timestamp
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}
