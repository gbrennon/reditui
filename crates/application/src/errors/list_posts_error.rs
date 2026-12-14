use std::{error::Error, fmt};

use super::RedditPostsPortError;

#[derive(Clone, Debug, Eq, PartialEq)]
enum ListPostsErrorKind {
    InvalidRequest,
    OutboundFailure,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListPostsError {
    kind: ListPostsErrorKind,
    message: String,
}

impl ListPostsError {
    pub(crate) fn invalid_request(message: impl Into<String>) -> Self {
        Self {
            kind: ListPostsErrorKind::InvalidRequest,
            message: message.into(),
        }
    }

    pub(crate) fn outbound_failure(message: impl Into<String>) -> Self {
        Self {
            kind: ListPostsErrorKind::OutboundFailure,
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn is_invalid_request(&self) -> bool {
        self.kind == ListPostsErrorKind::InvalidRequest
    }

    pub fn is_outbound_failure(&self) -> bool {
        self.kind == ListPostsErrorKind::OutboundFailure
    }
}

impl From<RedditPostsPortError> for ListPostsError {
    fn from(error: RedditPostsPortError) -> Self {
        Self::outbound_failure(error.message().to_owned())
    }
}

impl fmt::Display for ListPostsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for ListPostsError {}
