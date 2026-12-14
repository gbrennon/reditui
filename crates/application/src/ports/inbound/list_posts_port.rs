use crate::{ListPostsError, ListPostsRequest, ListPostsResponse};

pub trait ListPostsPort {
    fn execute(&self, request: ListPostsRequest) -> Result<ListPostsResponse, ListPostsError>;
}
