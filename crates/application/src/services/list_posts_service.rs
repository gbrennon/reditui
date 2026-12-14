use reditui_domain::{
    ListNewPostsCommand, ListingCursor, Post, SubredditName, SubredditPostsListed,
};

use crate::{
    ListPostsError, ListPostsPort, ListPostsRequest, ListPostsResponse, PostResponse,
    RedditPostsPort,
};

pub struct ListPostsService {
    reddit_posts_port: Box<dyn RedditPostsPort>,
}

impl ListPostsService {
    pub fn new(reddit_posts_port: Box<dyn RedditPostsPort>) -> Self {
        Self { reddit_posts_port }
    }

    fn map_request(
        &self,
        request: ListPostsRequest,
    ) -> Result<ListNewPostsCommand, ListPostsError> {
        let subreddit = SubredditName::new(request.subreddit().to_owned())
            .map_err(|error| ListPostsError::invalid_request(error.to_string()))?;
        let after = request
            .after()
            .map(|value| ListingCursor::new(value.to_owned()))
            .transpose()
            .map_err(|error| ListPostsError::invalid_request(error.to_string()))?;

        ListNewPostsCommand::new(subreddit, request.limit(), after)
            .map_err(|error| ListPostsError::invalid_request(error.to_string()))
    }

    fn map_response(&self, event: SubredditPostsListed) -> ListPostsResponse {
        let feed = event.feed();
        let posts = feed
            .posts()
            .iter()
            .map(|post| self.map_post(post))
            .collect();
        let after = feed.after().map(|cursor| cursor.as_str().to_owned());

        ListPostsResponse::new(posts, after)
    }

    fn map_post(&self, post: &Post) -> PostResponse {
        PostResponse::new(
            post.id().as_str().to_owned(),
            post.title().as_str().to_owned(),
            post.author().to_owned(),
            post.score().value(),
            post.url().to_owned(),
        )
    }
}

impl ListPostsPort for ListPostsService {
    fn execute(&self, request: ListPostsRequest) -> Result<ListPostsResponse, ListPostsError> {
        let command = self.map_request(request)?;
        let event = self
            .reddit_posts_port
            .list_new_posts(command)
            .map_err(ListPostsError::from)?;

        Ok(self.map_response(event))
    }
}
