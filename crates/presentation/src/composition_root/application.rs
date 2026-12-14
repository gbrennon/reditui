use reditui_application::ListPostsRequest;

use crate::{PresentationError, handler::ListPostsHandler, tui::runner::TuiRunner};

pub struct PresentationApplication {
    handler: ListPostsHandler,
    runner: TuiRunner,
}

impl PresentationApplication {
    pub fn new(handler: ListPostsHandler) -> Self {
        Self {
            handler,
            runner: TuiRunner::new(),
        }
    }

    pub fn run(&self, subreddit: String, limit: u16) -> Result<(), PresentationError> {
        let request = ListPostsRequest::new(subreddit.clone(), limit, None);
        self.runner.run(&subreddit, request, &self.handler)
    }
}
