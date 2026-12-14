use crate::DomainValidationError;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PostTitle {
    value: String,
}

impl PostTitle {
    pub fn new(value: String) -> Result<Self, DomainValidationError> {
        if value.trim().is_empty() {
            return Err(DomainValidationError::new("a post title must not be empty"));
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
    fn accepts_and_preserves_a_non_empty_title() {
        let title = PostTitle::new("A post".to_owned()).expect("valid title");

        assert_eq!(title.as_str(), "A post");
    }

    #[test]
    fn rejects_empty_or_whitespace_only_titles() {
        assert!(PostTitle::new(String::new()).is_err());
        assert!(PostTitle::new("\t".to_owned()).is_err());
    }
}
