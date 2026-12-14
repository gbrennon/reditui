use reditui_application::{ListPostsError, ListPostsPort, ListPostsRequest, ListPostsResponse};

pub struct ErrorPort {
    error: ListPostsError,
}

impl ErrorPort {
    pub fn new(error: ListPostsError) -> Self {
        Self { error }
    }
}

impl ListPostsPort for ErrorPort {
    fn execute(&self, _request: ListPostsRequest) -> Result<ListPostsResponse, ListPostsError> {
        Err(self.error.clone())
    }
}
