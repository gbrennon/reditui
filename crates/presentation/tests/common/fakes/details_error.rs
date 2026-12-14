use reditui_application::{
    GetPostDetailsPort, GetPostDetailsRequest, ListPostsError, PostDetailsResponse,
};

pub struct DetailsErrorPort {
    error: ListPostsError,
}

impl DetailsErrorPort {
    pub fn new(error: ListPostsError) -> Self {
        Self { error }
    }
}

impl GetPostDetailsPort for DetailsErrorPort {
    fn execute(
        &self,
        _request: GetPostDetailsRequest,
    ) -> Result<PostDetailsResponse, ListPostsError> {
        Err(self.error.clone())
    }
}
