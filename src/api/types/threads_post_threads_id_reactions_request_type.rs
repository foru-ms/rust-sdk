pub use crate::prelude::*;

/// Type of reaction
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PostThreadsIDReactionsRequestType {
    #[serde(rename = "LIKE")]
    Like,
    #[serde(rename = "DISLIKE")]
    Dislike,
    #[serde(rename = "UPVOTE")]
    Upvote,
    #[serde(rename = "DOWNVOTE")]
    Downvote,
}
impl fmt::Display for PostThreadsIDReactionsRequestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Like => "LIKE",
            Self::Dislike => "DISLIKE",
            Self::Upvote => "UPVOTE",
            Self::Downvote => "DOWNVOTE",
        };
        write!(f, "{}", s)
    }
}
