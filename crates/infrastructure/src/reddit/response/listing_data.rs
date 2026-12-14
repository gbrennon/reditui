use serde::Deserialize;

use super::ListingChild;

#[derive(Debug, Deserialize)]
pub struct ListingData {
    after: Option<String>,
    children: Vec<ListingChild>,
}

impl ListingData {
    pub fn after(&self) -> Option<&str> {
        self.after.as_deref()
    }

    pub fn children(&self) -> &[ListingChild] {
        &self.children
    }
}
