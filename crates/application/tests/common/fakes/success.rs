use std::{cell::RefCell, rc::Rc};

use reditui_application::{RedditPostsPort, RedditPostsPortError};
use reditui_domain::{ListNewPostsCommand, SubredditPostsListed};

pub struct SuccessPort {
    commands: Rc<RefCell<Vec<ListNewPostsCommand>>>,
    response: SubredditPostsListed,
}

impl SuccessPort {
    pub fn new(
        commands: Rc<RefCell<Vec<ListNewPostsCommand>>>,
        response: SubredditPostsListed,
    ) -> Self {
        Self { commands, response }
    }
}

impl RedditPostsPort for SuccessPort {
    fn list_new_posts(
        &self,
        command: ListNewPostsCommand,
    ) -> Result<SubredditPostsListed, RedditPostsPortError> {
        self.commands.borrow_mut().push(command);
        Ok(self.response.clone())
    }
}
