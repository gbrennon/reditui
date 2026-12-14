use std::{cell::RefCell, rc::Rc};

use reditui_application::{ListPostsError, ListPostsPort, ListPostsRequest, ListPostsResponse};

pub struct ForwardingPort {
    requests: Rc<RefCell<Vec<ListPostsRequest>>>,
    response: ListPostsResponse,
}

impl ForwardingPort {
    pub fn new(requests: Rc<RefCell<Vec<ListPostsRequest>>>, response: ListPostsResponse) -> Self {
        Self { requests, response }
    }
}

impl ListPostsPort for ForwardingPort {
    fn execute(&self, request: ListPostsRequest) -> Result<ListPostsResponse, ListPostsError> {
        self.requests.borrow_mut().push(request);
        Ok(self.response.clone())
    }
}
