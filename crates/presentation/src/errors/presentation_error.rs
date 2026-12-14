use std::{error::Error, fmt, io};

use reditui_application::ListPostsError;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PresentationError {
    message: String,
}

impl PresentationError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl From<ListPostsError> for PresentationError {
    fn from(error: ListPostsError) -> Self {
        Self::new(error.to_string())
    }
}

impl From<io::Error> for PresentationError {
    fn from(error: io::Error) -> Self {
        Self::new(error.to_string())
    }
}

impl fmt::Display for PresentationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for PresentationError {}
