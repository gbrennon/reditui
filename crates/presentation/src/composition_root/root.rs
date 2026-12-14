use reditui_infrastructure::ApplicationContainer;

use super::PresentationApplication;
use crate::handler::ListPostsHandler;

pub struct CompositionRoot;

impl CompositionRoot {
    pub fn compose(container: ApplicationContainer) -> PresentationApplication {
        let list_posts_port = container.list_posts_port();
        let handler = ListPostsHandler::new(list_posts_port);
        PresentationApplication::new(handler)
    }
}
