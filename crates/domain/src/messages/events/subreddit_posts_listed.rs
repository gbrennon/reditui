use crate::SubredditFeed;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SubredditPostsListed {
    feed: SubredditFeed,
}

impl SubredditPostsListed {
    pub fn new(feed: SubredditFeed) -> Self {
        Self { feed }
    }

    pub fn feed(&self) -> &SubredditFeed {
        &self.feed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Post, PostId, PostScore, PostTitle, SubredditFeed, SubredditName};

    #[test]
    fn preserves_the_resulting_feed_payload() {
        let subreddit = SubredditName::new("rust".to_owned()).expect("valid subreddit");
        let post = Post::new(
            PostId::new("abc".to_owned()).expect("valid id"),
            PostTitle::new("A post".to_owned()).expect("valid title"),
            "author".to_owned(),
            PostScore::new(10),
            "https://example.test/post".to_owned(),
        );
        let mut feed = SubredditFeed::new(subreddit);
        feed.record_listing(vec![post], None);
        let event = SubredditPostsListed::new(feed.clone());

        assert_eq!(event.feed(), &feed);
    }
}
