use crate::PostScore;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Comment {
    author: String,
    score: PostScore,
    body: String,
}

impl Comment {
    pub fn new(author: String, score: PostScore, body: String) -> Self {
        Self {
            author,
            score,
            body,
        }
    }

    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn score(&self) -> &PostScore {
        &self.score
    }

    pub fn body(&self) -> &str {
        &self.body
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PostScore;

    #[test]
    fn exposes_comment_content_without_public_fields() {
        let comment = Comment::new("author".to_owned(), PostScore::new(3), "body".to_owned());

        assert_eq!(comment.author(), "author");
        assert_eq!(comment.score().value(), 3);
        assert_eq!(comment.body(), "body");
    }
}
