use std::{error::Error, fmt};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RedditPostsError {
    message: String,
}

pub type RedditPostsPortError = RedditPostsError;

impl RedditPostsError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for RedditPostsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for RedditPostsError {}
