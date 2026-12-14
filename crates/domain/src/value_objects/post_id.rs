use crate::DomainValidationError;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PostId {
    value: String,
}

impl PostId {
    pub fn new(value: String) -> Result<Self, DomainValidationError> {
        if value.trim().is_empty() {
            return Err(DomainValidationError::new("a post ID must not be empty"));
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
    fn accepts_and_preserves_a_non_empty_id() {
        let id = PostId::new("abc123".to_owned()).expect("valid id");

        assert_eq!(id.as_str(), "abc123");
    }

    #[test]
    fn rejects_empty_or_whitespace_only_ids() {
        assert!(PostId::new(String::new()).is_err());
        assert!(PostId::new(" ".to_owned()).is_err());
    }
}
