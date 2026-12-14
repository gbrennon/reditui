use reditui_application::{ListPostsPort, ListPostsRequest};
use reditui_infrastructure::{ApplicationContainer, RedditApiConfig};

use super::common::{TestServer, fixtures};

#[test]
fn returns_a_usable_application_inbound_port() {
    let server = TestServer::start(200, fixtures::success_listing::BODY);
    let config = RedditApiConfig::new(server.base_url(), "reditui-container-test/0.1");
    let port: Box<dyn ListPostsPort> = ApplicationContainer::new(config).list_posts_port();

    let response = port
        .execute(ListPostsRequest::new("rust".to_owned(), 10, None))
        .expect("container port should execute successfully");
    let request = server.finish();

    assert_eq!(request.path(), "/r/rust/new.json?limit=10");
    assert_eq!(request.user_agent(), Some("reditui-container-test/0.1"));
    assert_eq!(response.posts().len(), 1);
    assert_eq!(response.posts()[0].id(), "abc123");
    assert_eq!(response.after(), Some("t3_next"));
}
