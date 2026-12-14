use httpmock::{Mock, MockServer};
use reditui_application::RedditPostsPort;
use reditui_domain::{ListNewPostsCommand, SubredditName};
use reditui_infrastructure::{RedditApiConfig, RedditPostsAdapter, RedditSession};

use super::common::fixture_path;

#[test]
fn sends_bearer_token_to_oauth_listing_endpoint() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("authenticated_listing.yaml"));
    let config = RedditApiConfig::new("https://anonymous.example", "reditui-test/0.1")
        .with_oauth_base_url(server.base_url());
    let adapter = RedditPostsAdapter::with_session(
        config,
        Some(RedditSession::new("access-token", None, 3600)),
    );
    let command = ListNewPostsCommand::new(
        SubredditName::new("rust".to_owned()).expect("valid subreddit"),
        25,
        None,
    )
    .expect("valid listing command");

    let event = adapter
        .list_new_posts(command)
        .expect("authenticated listing succeeds");

    assert_eq!(event.feed().posts()[0].author(), "alice");
    assert_eq!(Mock::new(playback.ids[0], &server).calls(), 1);
}

#[test]
fn rejects_expired_session_before_http_request() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("no_request.yaml"));
    let adapter = RedditPostsAdapter::with_session(
        RedditApiConfig::new(server.base_url(), "reditui-test/0.1"),
        Some(RedditSession::new("expired-token", None, 0)),
    );
    let command = ListNewPostsCommand::new(
        SubredditName::new("rust".to_owned()).expect("valid subreddit"),
        25,
        None,
    )
    .expect("valid listing command");

    let error = adapter
        .list_new_posts(command)
        .expect_err("expired sessions should be rejected");
    assert!(error.message().contains("session expired"));
    assert_eq!(Mock::new(playback.ids[0], &server).calls(), 0);
}
