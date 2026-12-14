use serde::Deserialize;

use super::CommentData;

#[derive(Debug, Deserialize)]
pub struct CommentChild {
    kind: String,
    data: CommentData,
}

impl CommentChild {
    pub fn data(&self) -> &CommentData {
        &self.data
    }
    pub fn kind(&self) -> &str {
        &self.kind
    }
}
