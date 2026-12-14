use serde::Deserialize;

use super::PostData;

#[derive(Debug, Deserialize)]
pub struct ListingChild {
    data: PostData,
}

impl ListingChild {
    pub fn data(&self) -> &PostData {
        &self.data
    }
}
