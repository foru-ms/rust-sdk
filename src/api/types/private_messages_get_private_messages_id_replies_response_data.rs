pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetPrivateMessagesIDRepliesResponseData {
    pub items: Vec<GetPrivateMessagesIDRepliesResponseDataItemsItem>,
    #[serde(rename = "nextCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    pub count: i64,
}
