#[derive(Clone)]
pub struct RedditApiConfig {
    base_url: String,
    oauth_base_url: String,
    user_agent: String,
}

impl RedditApiConfig {
    pub fn new(base_url: impl Into<String>, user_agent: impl Into<String>) -> Self {
        let base_url = base_url.into();
        Self {
            oauth_base_url: "https://oauth.reddit.com".to_owned(),
            base_url,
            user_agent: user_agent.into(),
        }
    }

    pub fn with_oauth_base_url(mut self, oauth_base_url: impl Into<String>) -> Self {
        self.oauth_base_url = oauth_base_url.into();
        self
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn oauth_base_url(&self) -> &str {
        &self.oauth_base_url
    }

    pub fn user_agent(&self) -> &str {
        &self.user_agent
    }
}
