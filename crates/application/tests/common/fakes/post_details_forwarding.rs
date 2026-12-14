use std::{cell::RefCell, rc::Rc};

use reditui_application::{RedditPostDetailsPort, RedditPostsPortError};
use reditui_domain::{GetPostDetailsCommand, PostDetails};

pub struct PostDetailsForwardingPort {
    commands: Rc<RefCell<Vec<GetPostDetailsCommand>>>,
    response: PostDetails,
}

impl PostDetailsForwardingPort {
    pub fn new(commands: Rc<RefCell<Vec<GetPostDetailsCommand>>>, response: PostDetails) -> Self {
        Self { commands, response }
    }
}

impl RedditPostDetailsPort for PostDetailsForwardingPort {
    fn get_post_details(
        &self,
        command: GetPostDetailsCommand,
    ) -> Result<PostDetails, RedditPostsPortError> {
        self.commands.borrow_mut().push(command);
        Ok(self.response.clone())
    }
}
