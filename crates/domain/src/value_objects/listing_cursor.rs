use crate::DomainValidationError;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListingCursor {
    value: String,
}

impl ListingCursor {
    pub fn new(value: String) -> Result<Self, DomainValidationError> {
        if value.trim().is_empty() {
            return Err(DomainValidationError::new(
                "a listing cursor must not be empty",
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
    fn accepts_and_preserves_a_non_empty_cursor() {
        let cursor = ListingCursor::new("t3_next".to_owned()).expect("valid cursor");

        assert_eq!(cursor.as_str(), "t3_next");
    }

    #[test]
    fn rejects_empty_or_whitespace_only_cursors() {
        assert!(ListingCursor::new(String::new()).is_err());
        assert!(ListingCursor::new("  ".to_owned()).is_err());
    }
}
