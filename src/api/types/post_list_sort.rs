pub use crate::prelude::*;

/// Sort posts by creation time
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PostListSort {
    #[serde(rename = "newest")]
    Newest,
    #[serde(rename = "oldest")]
    Oldest,
}
impl fmt::Display for PostListSort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Newest => "newest",
            Self::Oldest => "oldest",
        };
        write!(f, "{}", s)
    }
}
