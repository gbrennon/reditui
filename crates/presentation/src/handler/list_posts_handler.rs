use reditui_application::{ListPostsError, ListPostsPort, ListPostsRequest, ListPostsResponse};

pub struct ListPostsHandler {
    list_posts_port: Box<dyn ListPostsPort>,
}

impl ListPostsHandler {
    pub fn new(list_posts_port: Box<dyn ListPostsPort>) -> Self {
        Self { list_posts_port }
    }

    pub fn handle(&self, request: ListPostsRequest) -> Result<ListPostsResponse, ListPostsError> {
        self.list_posts_port.execute(request)
    }
}
