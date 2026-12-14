use reditui_domain::{ListNewPostsCommand, SubredditPostsListed};

use crate::RedditPostsPortError;

pub trait RedditPostsPort {
    fn list_new_posts(
        &self,
        command: ListNewPostsCommand,
    ) -> Result<SubredditPostsListed, RedditPostsPortError>;
}
