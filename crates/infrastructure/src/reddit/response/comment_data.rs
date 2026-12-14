use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CommentData {
    author: Option<String>,
    score: Option<i64>,
    body: Option<String>,
}

impl CommentData {
    pub fn author(&self) -> Option<&str> {
        self.author.as_deref()
    }

    pub fn score(&self) -> Option<i64> {
        self.score
    }

    pub fn body(&self) -> Option<&str> {
        self.body.as_deref()
    }
}
