use httpmock::{Mock, MockServer};
use reditui_application::{ListPostsPort, ListPostsRequest};
use reditui_infrastructure::{ApplicationContainer, RedditApiConfig};

use super::common::fixture_path;

#[test]
fn returns_a_usable_application_inbound_port() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("container_success_listing.yaml"));
    let config = RedditApiConfig::new(server.base_url(), "reditui-container-test/0.1");
    let port: Box<dyn ListPostsPort> = ApplicationContainer::new(config).list_posts_port();

    let response = port
        .execute(ListPostsRequest::new("rust".to_owned(), 10, None))
        .expect("container port should execute successfully");

    for id in playback.ids {
        Mock::new(id, &server).assert_calls(1);
    }
    assert_eq!(response.posts().len(), 1);
    assert_eq!(response.posts()[0].id(), "abc123");
    assert_eq!(response.after(), Some("t3_next"));
}
