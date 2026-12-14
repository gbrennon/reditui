use std::{cell::RefCell, rc::Rc};

use reditui_application::{
    GetPostDetailsPort, GetPostDetailsRequest, ListPostsError, PostDetailsResponse,
};

pub struct DetailsForwardingPort {
    requests: Rc<RefCell<Vec<GetPostDetailsRequest>>>,
    response: PostDetailsResponse,
}

impl DetailsForwardingPort {
    pub fn new(
        requests: Rc<RefCell<Vec<GetPostDetailsRequest>>>,
        response: PostDetailsResponse,
    ) -> Self {
        Self { requests, response }
    }
}

impl GetPostDetailsPort for DetailsForwardingPort {
    fn execute(
        &self,
        request: GetPostDetailsRequest,
    ) -> Result<PostDetailsResponse, ListPostsError> {
        self.requests.borrow_mut().push(request);
        Ok(self.response.clone())
    }
}
