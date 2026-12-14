use serde::Deserialize;

use super::PostData;

#[derive(Debug, Deserialize)]
pub(crate) struct ListingChild {
    data: PostData,
}

impl ListingChild {
    pub(crate) fn data(&self) -> &PostData {
        &self.data
    }
}
