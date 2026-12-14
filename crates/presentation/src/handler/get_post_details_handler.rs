use reditui_application::{
    GetPostDetailsPort, GetPostDetailsRequest, ListPostsError, PostDetailsResponse,
};

pub struct GetPostDetailsHandler {
    get_post_details_port: Box<dyn GetPostDetailsPort>,
}

impl GetPostDetailsHandler {
    pub fn new(get_post_details_port: Box<dyn GetPostDetailsPort>) -> Self {
        Self {
            get_post_details_port,
        }
    }

    pub fn handle(
        &self,
        request: GetPostDetailsRequest,
    ) -> Result<PostDetailsResponse, ListPostsError> {
        self.get_post_details_port.execute(request)
    }
}
