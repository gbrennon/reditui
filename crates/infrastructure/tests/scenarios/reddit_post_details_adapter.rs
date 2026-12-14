use httpmock::{Mock, MockServer};
use reditui_application::RedditPostDetailsPort;
use reditui_domain::{GetPostDetailsCommand, PostId, SubredditName};
use reditui_infrastructure::{RedditApiConfig, RedditPostsAdapter, RedditSession};

use super::common::fixture_path;

fn command() -> GetPostDetailsCommand {
    command_for("rust")
}

fn command_for(subreddit: &str) -> GetPostDetailsCommand {
    GetPostDetailsCommand::new(
        SubredditName::new(subreddit.to_owned()).expect("valid subreddit"),
        PostId::new("abc123".to_owned()).expect("valid post id"),
    )
}

#[test]
fn maps_post_details_and_comments() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("post_details.yaml"));
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let details = adapter
        .get_post_details(command())
        .expect("details should map successfully");

    Mock::new(playback.ids[0], &server).assert_calls(1);
    assert_eq!(details.post().id().as_str(), "abc123");
    assert_eq!(details.post().title().as_str(), "A fixture post");
    assert_eq!(details.body(), "A fixture body");
    assert_eq!(details.comments().len(), 1);
    assert_eq!(details.comments()[0].author(), "bob");
    assert_eq!(details.comments()[0].score().value(), 7);
    assert_eq!(details.comments()[0].body(), "A fixture comment");
}

#[test]
fn sends_authenticated_details_request_to_oauth_base() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("authenticated_post_details.yaml"));
    let config = RedditApiConfig::new(server.base_url(), "reditui-test/0.1")
        .with_oauth_base_url(server.base_url());
    let adapter = RedditPostsAdapter::with_session(
        config,
        Some(RedditSession::new("access-token", None, 3600)),
    );

    let details = adapter
        .get_post_details(command())
        .expect("authenticated details should map successfully");

    Mock::new(playback.ids[0], &server).assert_calls(1);
    assert_eq!(
        details.post().title().as_str(),
        "Authenticated fixture post"
    );
    assert_eq!(details.comments()[0].body(), "Authenticated comment");
}
#[test]
fn rejects_comments_with_missing_required_fields() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("malformed_post_details.yaml"));
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let error = adapter
        .get_post_details(command())
        .expect_err("missing comment body should be rejected");

    Mock::new(playback.ids[0], &server).assert_calls(1);
    assert!(error.message().contains("missing a body"));
}
#[test]
fn maps_a_post_without_comments() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("empty_post_comments.yaml"));
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let details = adapter
        .get_post_details(command())
        .expect("empty comments should map successfully");

    Mock::new(playback.ids[0], &server).assert_calls(1);
    assert!(details.comments().is_empty());
}

#[test]
fn encodes_reserved_subreddit_characters_as_one_path_segment() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("encoded_post_details.yaml"));
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    adapter
        .get_post_details(command_for("rust/foo"))
        .expect("encoded subreddit details should map successfully");

    Mock::new(playback.ids[0], &server).assert_calls(1);
}

#[test]
fn maps_non_success_details_status_to_application_error() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("post_details_http_error.yaml"));
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let error = adapter
        .get_post_details(command())
        .expect_err("HTTP failure should be returned");

    Mock::new(playback.ids[0], &server).assert_calls(1);
    assert!(error.message().contains("HTTP status 503"));
}
