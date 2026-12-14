use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Clone)]
pub struct RedditSession {
    access_token: String,
    refresh_token: Option<String>,
    expires_at: u64,
}

impl RedditSession {
    pub fn new(
        access_token: impl Into<String>,
        refresh_token: Option<String>,
        expires_in: u64,
    ) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs();
        Self {
            access_token: access_token.into(),
            refresh_token,
            expires_at: now.saturating_add(expires_in),
        }
    }

    pub fn access_token(&self) -> &str {
        &self.access_token
    }

    pub fn refresh_token(&self) -> Option<&str> {
        self.refresh_token.as_deref()
    }

    pub fn is_expired(&self) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs();
        now >= self.expires_at
    }
}
