pub use crate::prelude::*;

/// Filter by interaction type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PostListType {
    #[serde(rename = "created")]
    Created,
    #[serde(rename = "liked")]
    Liked,
    #[serde(rename = "disliked")]
    Disliked,
    #[serde(rename = "upvoted")]
    Upvoted,
    #[serde(rename = "downvoted")]
    Downvoted,
}
impl fmt::Display for PostListType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Created => "created",
            Self::Liked => "liked",
            Self::Disliked => "disliked",
            Self::Upvoted => "upvoted",
            Self::Downvoted => "downvoted",
        };
        write!(f, "{}", s)
    }
}
