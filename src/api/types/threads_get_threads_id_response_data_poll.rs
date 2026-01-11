pub use crate::prelude::*;

/// Poll data
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetThreadsIDResponseDataPoll {
    /// Poll title
    pub title: String,
    /// Poll options
    pub options: Vec<GetThreadsIDResponseDataPollOptionsItem>,
}
