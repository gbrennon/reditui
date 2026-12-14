use super::PostResponse;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListPostsResponse {
    posts: Vec<PostResponse>,
    after: Option<String>,
}

impl ListPostsResponse {
    pub fn new(posts: Vec<PostResponse>, after: Option<String>) -> Self {
        Self { posts, after }
    }

    pub fn posts(&self) -> &[PostResponse] {
        &self.posts
    }

    pub fn after(&self) -> Option<&str> {
        self.after.as_deref()
    }
}
