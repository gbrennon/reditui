use crate::{GetPostDetailsRequest, ListPostsError, PostDetailsResponse};

pub trait GetPostDetailsPort {
    fn execute(
        &self,
        request: GetPostDetailsRequest,
    ) -> Result<PostDetailsResponse, ListPostsError>;
}
