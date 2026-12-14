use std::{
    error::Error,
    fmt::{Display, Formatter},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DomainValidationError {
    message: String,
}

impl DomainValidationError {
    pub(crate) fn new(message: &'static str) -> Self {
        Self {
            message: message.to_owned(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl Display for DomainValidationError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for DomainValidationError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_domain_validation_message() {
        let error = DomainValidationError::new("a subreddit name is required");

        assert_eq!(error.message(), "a subreddit name is required");
        assert_eq!(error.to_string(), "a subreddit name is required");
    }
}
