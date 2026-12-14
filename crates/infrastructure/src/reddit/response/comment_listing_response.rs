use serde::Deserialize;

use super::CommentListingData;

#[derive(Debug, Deserialize)]
pub struct CommentListingResponse {
    data: CommentListingData,
}

impl CommentListingResponse {
    pub fn data(&self) -> &CommentListingData {
        &self.data
    }
}
