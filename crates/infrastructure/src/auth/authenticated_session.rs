use super::RedditSession;

pub struct AuthenticatedSession {
    username: String,
    session: RedditSession,
}

impl AuthenticatedSession {
    pub fn new(username: impl Into<String>, session: RedditSession) -> Self {
        Self {
            username: username.into(),
            session,
        }
    }

    pub fn username(&self) -> &str {
        &self.username
    }

    pub fn session(&self) -> &RedditSession {
        &self.session
    }
}
