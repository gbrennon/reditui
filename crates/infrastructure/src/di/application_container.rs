use reditui_application::{ListPostsPort, ListPostsService};

use crate::{config::RedditApiConfig, reddit::RedditPostsAdapter};

pub struct ApplicationContainer {
    reddit_posts_adapter: RedditPostsAdapter,
}

impl ApplicationContainer {
    pub fn new(config: RedditApiConfig) -> Self {
        let adapter = RedditPostsAdapter::new(config.base_url(), config.user_agent());
        Self {
            reddit_posts_adapter: adapter,
        }
    }

    pub fn list_posts_port(self) -> Box<dyn ListPostsPort> {
        Box::new(ListPostsService::new(Box::new(self.reddit_posts_adapter)))
    }
}
