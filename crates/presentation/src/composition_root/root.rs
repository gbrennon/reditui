use reditui_infrastructure::ApplicationContainer;

use super::PresentationApplication;
use crate::handler::{GetPostDetailsHandler, ListPostsHandler};

pub struct CompositionRoot;

impl CompositionRoot {
    pub fn compose(container: ApplicationContainer) -> PresentationApplication {
        let (list_posts_port, post_details_port) = container.application_ports();
        let handler = ListPostsHandler::new(list_posts_port);
        let details_handler = GetPostDetailsHandler::new(post_details_port);
        PresentationApplication::new(handler, details_handler)
    }
}
