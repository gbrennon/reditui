use std::{cell::RefCell, rc::Rc};

use reditui_application::{RedditPostsPort, RedditPostsPortError};
use reditui_domain::{ListNewPostsCommand, SubredditPostsListed};

pub struct OutboundErrorPort {
    commands: Rc<RefCell<Vec<ListNewPostsCommand>>>,
    error: RedditPostsPortError,
}

impl OutboundErrorPort {
    pub fn new(
        commands: Rc<RefCell<Vec<ListNewPostsCommand>>>,
        error: RedditPostsPortError,
    ) -> Self {
        Self { commands, error }
    }
}

impl RedditPostsPort for OutboundErrorPort {
    fn list_new_posts(
        &self,
        command: ListNewPostsCommand,
    ) -> Result<SubredditPostsListed, RedditPostsPortError> {
        self.commands.borrow_mut().push(command);
        Err(self.error.clone())
    }
}
