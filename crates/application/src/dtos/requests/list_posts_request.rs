#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListPostsRequest {
    subreddit: String,
    limit: u16,
    after: Option<String>,
}

impl ListPostsRequest {
    pub fn new(subreddit: String, limit: u16, after: Option<String>) -> Self {
        Self {
            subreddit,
            limit,
            after,
        }
    }

    pub fn subreddit(&self) -> &str {
        &self.subreddit
    }

    pub fn limit(&self) -> u16 {
        self.limit
    }

    pub fn after(&self) -> Option<&str> {
        self.after.as_deref()
    }
}
