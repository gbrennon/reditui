#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GetPostDetailsRequest {
    subreddit: String,
    post_id: String,
}

impl GetPostDetailsRequest {
    pub fn new(subreddit: String, post_id: String) -> Self {
        Self { subreddit, post_id }
    }

    pub fn subreddit(&self) -> &str {
        &self.subreddit
    }

    pub fn post_id(&self) -> &str {
        &self.post_id
    }
}
