use serde::Deserialize;

use super::CommentChild;

#[derive(Debug, Deserialize)]
pub struct CommentListingData {
    children: Vec<CommentChild>,
}

impl CommentListingData {
    pub fn children(&self) -> &[CommentChild] {
        &self.children
    }
}
