#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommentResponse {
    author: String,
    score: i64,
    body: String,
}

impl CommentResponse {
    pub fn new(author: String, score: i64, body: String) -> Self {
        Self {
            author,
            score,
            body,
        }
    }

    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn score(&self) -> i64 {
        self.score
    }

    pub fn body(&self) -> &str {
        &self.body
    }
}
