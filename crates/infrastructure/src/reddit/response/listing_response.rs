use serde::Deserialize;

use super::ListingData;

#[derive(Debug, Deserialize)]
pub struct ListingResponse {
    data: ListingData,
}

impl ListingResponse {
    pub fn data(&self) -> &ListingData {
        &self.data
    }
}
