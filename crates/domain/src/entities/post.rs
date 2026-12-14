use crate::{PostId, PostScore, PostTitle};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Post {
    id: PostId,
    title: PostTitle,
    author: String,
    score: PostScore,
    url: String,
}

impl Post {
    pub fn new(
        id: PostId,
        title: PostTitle,
        author: String,
        score: PostScore,
        url: String,
    ) -> Self {
        Self {
            id,
            title,
            author,
            score,
            url,
        }
    }

    pub fn id(&self) -> &PostId {
        &self.id
    }

    pub fn title(&self) -> &PostTitle {
        &self.title
    }

    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn score(&self) -> &PostScore {
        &self.score
    }

    pub fn url(&self) -> &str {
        &self.url
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PostId, PostScore, PostTitle};

    #[test]
    fn exposes_post_data_without_public_fields_or_setters() {
        let id = PostId::new("abc123".to_owned()).expect("valid id");
        let title = PostTitle::new("A post".to_owned()).expect("valid title");
        let score = PostScore::new(-7);
        let post = Post::new(
            id.clone(),
            title.clone(),
            "author".to_owned(),
            score,
            "https://example.test/post".to_owned(),
        );

        assert_eq!(post.id(), &id);
        assert_eq!(post.title(), &title);
        assert_eq!(post.author(), "author");
        assert_eq!(post.score().value(), -7);
        assert_eq!(post.url(), "https://example.test/post");
    }
}
