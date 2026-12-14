use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct PostData {
    id: String,
    title: String,
    author: Option<String>,
    score: i64,
    url: String,
    #[serde(default)]
    selftext: String,
}

impl PostData {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn author(&self) -> Option<&str> {
        self.author.as_deref()
    }

    pub fn score(&self) -> i64 {
        self.score
    }

    pub fn url(&self) -> &str {
        &self.url
    }
    pub fn selftext(&self) -> &str {
        &self.selftext
    }
}
