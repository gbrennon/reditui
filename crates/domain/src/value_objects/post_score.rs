#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PostScore {
    value: i64,
}

impl PostScore {
    pub fn new(value: i64) -> Self {
        Self { value }
    }

    pub fn value(&self) -> i64 {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_signed_scores() {
        assert_eq!(PostScore::new(-42).value(), -42);
        assert_eq!(PostScore::new(0).value(), 0);
        assert_eq!(PostScore::new(42).value(), 42);
    }
}
