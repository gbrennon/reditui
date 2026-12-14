use reditui_domain::{GetPostDetailsCommand, PostDetails};

use crate::RedditPostsPortError;

pub trait RedditPostDetailsPort {
    fn get_post_details(
        &self,
        command: GetPostDetailsCommand,
    ) -> Result<PostDetails, RedditPostsPortError>;
}
