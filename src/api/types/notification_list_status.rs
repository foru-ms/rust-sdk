pub use crate::prelude::*;

/// Filter by notification status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum NotificationListStatus {
    #[serde(rename = "read")]
    Read,
    #[serde(rename = "unread")]
    Unread,
    #[serde(rename = "dismissed")]
    Dismissed,
    #[serde(rename = "archived")]
    Archived,
}
impl fmt::Display for NotificationListStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Read => "read",
            Self::Unread => "unread",
            Self::Dismissed => "dismissed",
            Self::Archived => "archived",
        };
        write!(f, "{}", s)
    }
}
