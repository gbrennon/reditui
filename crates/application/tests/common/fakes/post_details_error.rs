use std::{cell::RefCell, rc::Rc};

use reditui_application::{RedditPostDetailsPort, RedditPostsPortError};
use reditui_domain::{GetPostDetailsCommand, PostDetails};

pub struct PostDetailsErrorPort {
    commands: Rc<RefCell<Vec<GetPostDetailsCommand>>>,
    error: RedditPostsPortError,
}

impl PostDetailsErrorPort {
    pub fn new(
        commands: Rc<RefCell<Vec<GetPostDetailsCommand>>>,
        error: RedditPostsPortError,
    ) -> Self {
        Self { commands, error }
    }
}

impl RedditPostDetailsPort for PostDetailsErrorPort {
    fn get_post_details(
        &self,
        command: GetPostDetailsCommand,
    ) -> Result<PostDetails, RedditPostsPortError> {
        self.commands.borrow_mut().push(command);
        Err(self.error.clone())
    }
}
