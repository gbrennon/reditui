use crate::{ListingCursor, Post, SubredditName};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SubredditFeed {
    subreddit: SubredditName,
    posts: Vec<Post>,
    after: Option<ListingCursor>,
}

impl SubredditFeed {
    pub fn new(subreddit: SubredditName) -> Self {
        Self {
            subreddit,
            posts: Vec::new(),
            after: None,
        }
    }

    pub fn record_listing(&mut self, posts: Vec<Post>, after: Option<ListingCursor>) {
        (self.posts, self.after) = (posts, after);
    }

    pub fn subreddit(&self) -> &SubredditName {
        &self.subreddit
    }

    pub fn posts(&self) -> &[Post] {
        &self.posts
    }

    pub fn after(&self) -> Option<&ListingCursor> {
        self.after.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ListingCursor, Post, PostId, PostScore, PostTitle, SubredditName};

    fn post(id: &str, title: &str) -> Post {
        Post::new(
            PostId::new(id.to_owned()).expect("valid id"),
            PostTitle::new(title.to_owned()).expect("valid title"),
            "author".to_owned(),
            PostScore::new(1),
            format!("https://example.test/{id}"),
        )
    }

    #[test]
    fn replaces_posts_and_cursor_together() {
        let subreddit = SubredditName::new("rust".to_owned()).expect("valid subreddit");
        let first_post = post("first", "First");
        let second_post = post("second", "Second");
        let first_cursor = ListingCursor::new("after-first".to_owned()).expect("valid cursor");
        let mut feed = SubredditFeed::new(subreddit.clone());

        feed.record_listing(vec![first_post], Some(first_cursor));
        feed.record_listing(vec![second_post.clone()], None);

        assert_eq!(feed.subreddit(), &subreddit);
        assert_eq!(feed.posts(), &[second_post]);
        assert_eq!(feed.after(), None);
    }
}
