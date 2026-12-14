use crate::{Comment, Post};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PostDetails {
    post: Post,
    body: String,
    comments: Vec<Comment>,
}

impl PostDetails {
    pub fn new(post: Post, body: String, comments: Vec<Comment>) -> Self {
        Self {
            post,
            body,
            comments,
        }
    }

    pub fn post(&self) -> &Post {
        &self.post
    }

    pub fn body(&self) -> &str {
        &self.body
    }

    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Comment, Post, PostId, PostScore, PostTitle};

    fn post() -> Post {
        Post::new(
            PostId::new("abc123".to_owned()).expect("valid id"),
            PostTitle::new("A post".to_owned()).expect("valid title"),
            "author".to_owned(),
            PostScore::new(5),
            "https://reddit.com/r/rust/comments/abc123".to_owned(),
        )
    }

    #[test]
    fn exposes_post_body_and_comments() {
        let comment = Comment::new(
            "commenter".to_owned(),
            PostScore::new(2),
            "A comment".to_owned(),
        );
        let details = PostDetails::new(post(), "Post body".to_owned(), vec![comment.clone()]);

        assert_eq!(details.post(), &post());
        assert_eq!(details.body(), "Post body");
        assert_eq!(details.comments(), &[comment]);
    }

    #[test]
    fn permits_posts_without_comments() {
        let details = PostDetails::new(post(), String::new(), Vec::new());

        assert!(details.comments().is_empty());
    }
}
