#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PostResponse {
    id: String,
    title: String,
    author: String,
    score: i64,
    url: String,
}

impl PostResponse {
    pub fn new(id: String, title: String, author: String, score: i64, url: String) -> Self {
        Self {
            id,
            title,
            author,
            score,
            url,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn score(&self) -> i64 {
        self.score
    }

    pub fn url(&self) -> &str {
        &self.url
    }
}
