use serde::Deserialize;

use super::ListingData;

#[derive(Debug, Deserialize)]
pub(crate) struct ListingResponse {
    data: ListingData,
}

impl ListingResponse {
    pub(crate) fn data(&self) -> &ListingData {
        &self.data
    }
}
