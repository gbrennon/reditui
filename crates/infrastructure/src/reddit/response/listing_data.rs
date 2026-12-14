use serde::Deserialize;

use super::ListingChild;

#[derive(Debug, Deserialize)]
pub(crate) struct ListingData {
    after: Option<String>,
    children: Vec<ListingChild>,
}

impl ListingData {
    pub(crate) fn after(&self) -> Option<&str> {
        self.after.as_deref()
    }

    pub(crate) fn children(&self) -> &[ListingChild] {
        &self.children
    }
}
