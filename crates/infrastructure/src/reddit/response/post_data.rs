use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct PostData {
    id: String,
    title: String,
    author: Option<String>,
    score: i64,
    url: String,
}

impl PostData {
    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    pub(crate) fn title(&self) -> &str {
        &self.title
    }

    pub(crate) fn author(&self) -> Option<&str> {
        self.author.as_deref()
    }

    pub(crate) fn score(&self) -> i64 {
        self.score
    }

    pub(crate) fn url(&self) -> &str {
        &self.url
    }
}
