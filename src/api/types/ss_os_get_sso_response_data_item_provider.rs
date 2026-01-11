pub use crate::prelude::*;

/// SSO provider type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum GetSSOResponseDataItemProvider {
    #[serde(rename = "OKTA")]
    Okta,
    #[serde(rename = "AUTH0")]
    Auth0,
    SAML,
}
impl fmt::Display for GetSSOResponseDataItemProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Okta => "OKTA",
            Self::Auth0 => "AUTH0",
            Self::SAML => "SAML",
        };
        write!(f, "{}", s)
    }
}
