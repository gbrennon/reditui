use reditui_application::ListPostsRequest;

use crate::{
    PresentationError,
    handler::{GetPostDetailsHandler, ListPostsHandler},
    tui::runner::TuiRunner,
};

pub struct PresentationApplication {
    handler: ListPostsHandler,
    details_handler: GetPostDetailsHandler,
    runner: TuiRunner,
}

impl PresentationApplication {
    pub fn new(handler: ListPostsHandler, details_handler: GetPostDetailsHandler) -> Self {
        Self {
            handler,
            details_handler,
            runner: TuiRunner::new(),
        }
    }

    pub fn run(&self, subreddit: String, limit: u16) -> Result<(), PresentationError> {
        let request = ListPostsRequest::new(subreddit.clone(), limit, None);
        self.runner
            .run(&subreddit, request, &self.handler, &self.details_handler)
    }
}
