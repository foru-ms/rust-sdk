pub use crate::prelude::*;

/// Integration type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum GetIntegrationsResponseDataItemType {
    #[serde(rename = "SLACK")]
    Slack,
    #[serde(rename = "DISCORD")]
    Discord,
    #[serde(rename = "SALESFORCE")]
    Salesforce,
    #[serde(rename = "HUBSPOT")]
    Hubspot,
    #[serde(rename = "OKTA")]
    Okta,
    #[serde(rename = "AUTH0")]
    Auth0,
}
impl fmt::Display for GetIntegrationsResponseDataItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Slack => "SLACK",
            Self::Discord => "DISCORD",
            Self::Salesforce => "SALESFORCE",
            Self::Hubspot => "HUBSPOT",
            Self::Okta => "OKTA",
            Self::Auth0 => "AUTH0",
        };
        write!(f, "{}", s)
    }
}
