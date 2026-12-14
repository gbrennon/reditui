use super::{CommentResponse, PostResponse};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PostDetailsResponse {
    post: PostResponse,
    body: String,
    comments: Vec<CommentResponse>,
}

impl PostDetailsResponse {
    pub fn new(post: PostResponse, body: String, comments: Vec<CommentResponse>) -> Self {
        Self {
            post,
            body,
            comments,
        }
    }

    pub fn post(&self) -> &PostResponse {
        &self.post
    }

    pub fn body(&self) -> &str {
        &self.body
    }

    pub fn comments(&self) -> &[CommentResponse] {
        &self.comments
    }
}
