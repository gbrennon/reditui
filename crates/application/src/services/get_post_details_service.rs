use reditui_domain::{GetPostDetailsCommand, PostDetails, PostId, SubredditName};

use crate::{
    GetPostDetailsPort, GetPostDetailsRequest, ListPostsError, PostDetailsResponse, PostResponse,
    RedditPostDetailsPort, dtos::responses::CommentResponse,
};

pub struct GetPostDetailsService {
    reddit_post_details_port: Box<dyn RedditPostDetailsPort>,
}

impl GetPostDetailsService {
    pub fn new(reddit_post_details_port: Box<dyn RedditPostDetailsPort>) -> Self {
        Self {
            reddit_post_details_port,
        }
    }

    fn map_request(
        &self,
        request: GetPostDetailsRequest,
    ) -> Result<GetPostDetailsCommand, ListPostsError> {
        let subreddit = SubredditName::new(request.subreddit().to_owned())
            .map_err(|error| ListPostsError::invalid_request(error.to_string()))?;
        let post_id = PostId::new(request.post_id().to_owned())
            .map_err(|error| ListPostsError::invalid_request(error.to_string()))?;

        Ok(GetPostDetailsCommand::new(subreddit, post_id))
    }

    fn map_response(&self, details: PostDetails) -> PostDetailsResponse {
        let post = details.post();
        let post_response = PostResponse::new(
            post.id().as_str().to_owned(),
            post.title().as_str().to_owned(),
            post.author().to_owned(),
            post.score().value(),
            post.url().to_owned(),
        );
        let comments = details
            .comments()
            .iter()
            .map(|comment| {
                CommentResponse::new(
                    comment.author().to_owned(),
                    comment.score().value(),
                    comment.body().to_owned(),
                )
            })
            .collect();

        PostDetailsResponse::new(post_response, details.body().to_owned(), comments)
    }
}

impl GetPostDetailsPort for GetPostDetailsService {
    fn execute(
        &self,
        request: GetPostDetailsRequest,
    ) -> Result<PostDetailsResponse, ListPostsError> {
        let command = self.map_request(request)?;
        let details = self
            .reddit_post_details_port
            .get_post_details(command)
            .map_err(ListPostsError::from)?;

        Ok(self.map_response(details))
    }
}
