use httpmock::{Mock, MockServer};
use reditui_application::RedditPostsPort;
use reditui_domain::{ListNewPostsCommand, SubredditName};
use reditui_infrastructure::RedditPostsAdapter;

use super::common::fixture_path;

fn command() -> ListNewPostsCommand {
    command_for("rust")
}

fn command_for(subreddit: &str) -> ListNewPostsCommand {
    ListNewPostsCommand::new(
        SubredditName::new(subreddit.to_owned()).expect("valid subreddit"),
        25,
        Some(reditui_domain::ListingCursor::new("after-token".to_owned()).expect("valid cursor")),
    )
    .expect("valid listing command")
}

fn assert_playback_calls(server: &MockServer, ids: &[usize], expected: usize) {
    for id in ids {
        Mock::new(*id, server).assert_calls(expected);
    }
}

#[test]
fn maps_listing_and_sends_path_and_user_agent() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("success_listing.yaml"));
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let event = adapter
        .list_new_posts(command())
        .expect("listing should map successfully");
    assert_playback_calls(&server, &playback.ids, 1);

    assert_eq!(event.feed().subreddit().as_str(), "rust");
    assert_eq!(
        event.feed().after().expect("next cursor").as_str(),
        "t3_next"
    );
    assert_eq!(event.feed().posts().len(), 1);
    let post = &event.feed().posts()[0];
    assert_eq!(post.id().as_str(), "abc123");
    assert_eq!(post.title().as_str(), "A fixture post");
    assert_eq!(post.author(), "alice");
    assert_eq!(post.score().value(), 42);
    assert_eq!(post.url(), "https://example.test/posts/abc123");
}

#[test]
fn encodes_reserved_subreddit_characters_as_one_path_segment() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("reserved_subreddit.yaml"));
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    adapter
        .list_new_posts(command_for("rust/foo"))
        .expect("listing should map successfully");
    assert_playback_calls(&server, &playback.ids, 1);
}

#[test]
fn preserves_base_path_without_duplicate_slash() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("base_path_listing.yaml"));
    let base_url = format!("{}/api/", server.base_url());
    let adapter = RedditPostsAdapter::new(base_url, "reditui-test/0.1");

    adapter
        .list_new_posts(command())
        .expect("listing should map successfully");
    assert_playback_calls(&server, &playback.ids, 1);
}

#[test]
fn rejects_dot_only_subreddit_names_before_http_request() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("no_request.yaml"));
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    for subreddit in [".", ".."] {
        let error = adapter
            .list_new_posts(command_for(subreddit))
            .expect_err("dot-only subreddit names should be rejected");

        assert!(
            error
                .message()
                .contains("cannot be represented safely in a URL path")
        );
    }

    assert_playback_calls(&server, &playback.ids, 0);
}

#[test]
fn preserves_dot_containing_subreddit_segment_after_decoding() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("dotted_subreddit.yaml"));
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    adapter
        .list_new_posts(command_for("rust.foo"))
        .expect("listing should map successfully");
    assert_playback_calls(&server, &playback.ids, 1);
}

#[test]
fn maps_invalid_base_url_to_application_error() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("no_request.yaml"));
    let adapter = RedditPostsAdapter::new("not a URL", "reditui-test/0.1");

    let error = adapter
        .list_new_posts(command())
        .expect_err("invalid base URL should be returned");

    assert!(error.message().contains("invalid Reddit base URL"));
    assert_playback_calls(&server, &playback.ids, 0);
}

#[test]
fn maps_non_success_http_status_to_application_error() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("http_error.yaml"));
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let error = adapter
        .list_new_posts(command())
        .expect_err("HTTP failure should be returned");
    assert_playback_calls(&server, &playback.ids, 1);

    assert!(error.message().contains("HTTP status 503"));
}

#[test]
fn maps_malformed_listing_json_to_application_error() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("malformed_listing.yaml"));
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let error = adapter
        .list_new_posts(command())
        .expect_err("malformed JSON should be returned");
    assert_playback_calls(&server, &playback.ids, 1);

    assert!(error.message().contains("decode Reddit listing JSON"));
}

#[test]
fn maps_domain_rejection_to_application_error() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("domain_mapping_rejection.yaml"));
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let error = adapter
        .list_new_posts(command())
        .expect_err("domain mapping rejection should be returned");
    assert_playback_calls(&server, &playback.ids, 1);

    assert!(error.message().contains("invalid Reddit post ID"));
}
