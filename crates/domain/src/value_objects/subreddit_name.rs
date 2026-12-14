use crate::DomainValidationError;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SubredditName {
    value: String,
}

impl SubredditName {
    pub fn new(value: String) -> Result<Self, DomainValidationError> {
        if value.trim().is_empty() {
            return Err(DomainValidationError::new(
                "a subreddit name must not be empty",
            ));
        }

        Ok(Self { value })
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_and_preserves_a_non_empty_name() {
        let name = SubredditName::new("rust".to_owned()).expect("valid name");

        assert_eq!(name.as_str(), "rust");
    }

    #[test]
    fn rejects_empty_or_whitespace_only_names() {
        assert!(SubredditName::new(String::new()).is_err());
        assert!(SubredditName::new("   ".to_owned()).is_err());
    }
}
