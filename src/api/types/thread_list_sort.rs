pub use crate::prelude::*;

/// Sort criteria
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ThreadListSort {
    #[serde(rename = "newest")]
    Newest,
    #[serde(rename = "oldest")]
    Oldest,
    #[serde(rename = "activity")]
    Activity,
}
impl fmt::Display for ThreadListSort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Newest => "newest",
            Self::Oldest => "oldest",
            Self::Activity => "activity",
        };
        write!(f, "{}", s)
    }
}
