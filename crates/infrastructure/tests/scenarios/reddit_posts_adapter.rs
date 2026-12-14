use std::{
    io::{ErrorKind, Write},
    net::TcpListener,
    thread,
    time::{Duration, Instant},
};

use reditui_application::RedditPostsPort;
use reditui_domain::{ListNewPostsCommand, SubredditName};
use reditui_infrastructure::RedditPostsAdapter;

use super::common::{TestServer, fixtures};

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

fn request_probe() -> (String, thread::JoinHandle<bool>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind request probe");
    let address = listener.local_addr().expect("read request probe address");
    listener
        .set_nonblocking(true)
        .expect("configure request probe");

    let handle = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_millis(200);
        loop {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    stream
                        .write_all(
                            b"HTTP/1.1 503 Service Unavailable\r\n\
                              Content-Length: 0\r\n\
                              Connection: close\r\n\r\n",
                        )
                        .expect("write request probe response");
                    return true;
                }
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    if Instant::now() >= deadline {
                        return false;
                    }
                    thread::yield_now();
                }
                Err(error) => panic!("request probe failed: {error}"),
            }
        }
    });

    (format!("http://{address}"), handle)
}

#[test]
fn maps_listing_and_sends_path_and_user_agent() {
    let server = TestServer::start(200, fixtures::success_listing::BODY);
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let event = adapter
        .list_new_posts(command())
        .expect("listing should map successfully");
    let request = server.finish();

    assert_eq!(
        request.path(),
        "/r/rust/new.json?limit=25&after=after-token"
    );
    assert_eq!(request.user_agent(), Some("reditui-test/0.1"));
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
    let server = TestServer::start(200, fixtures::success_listing::BODY);
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let _event = adapter
        .list_new_posts(command_for("rust/foo"))
        .expect("listing should map successfully");
    let request = server.finish();

    assert_eq!(
        request.path(),
        "/r/rust%2Ffoo/new.json?limit=25&after=after-token"
    );
    assert_eq!(request.subreddit_segment().as_deref(), Some("rust/foo"));
}

#[test]
fn preserves_base_path_without_duplicate_slash() {
    let server = TestServer::start(200, fixtures::success_listing::BODY);
    let base_url = format!("{}/api/", server.base_url());
    let adapter = RedditPostsAdapter::new(base_url, "reditui-test/0.1");

    let _event = adapter
        .list_new_posts(command())
        .expect("listing should map successfully");
    let request = server.finish();

    assert_eq!(
        request.path(),
        "/api/r/rust/new.json?limit=25&after=after-token"
    );
}

#[test]
fn rejects_dot_only_subreddit_names_before_http_request() {
    for subreddit in [".", ".."] {
        let (base_url, probe) = request_probe();
        let adapter = RedditPostsAdapter::new(base_url, "reditui-test/0.1");

        let error = adapter
            .list_new_posts(command_for(subreddit))
            .expect_err("dot-only subreddit names should be rejected");

        assert!(
            error
                .message()
                .contains("cannot be represented safely in a URL path")
        );
        assert!(
            !probe.join().expect("join request probe"),
            "dot-only subreddit name must not send an HTTP request"
        );
    }
}

#[test]
fn preserves_dot_containing_subreddit_segment_after_decoding() {
    let server = TestServer::start(200, fixtures::success_listing::BODY);
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let _event = adapter
        .list_new_posts(command_for("rust.foo"))
        .expect("listing should map successfully");
    let request = server.finish();

    assert_eq!(
        request.path(),
        "/r/rust.foo/new.json?limit=25&after=after-token"
    );
    assert_eq!(request.subreddit_segment().as_deref(), Some("rust.foo"));
}

#[test]
fn maps_invalid_base_url_to_application_error() {
    let adapter = RedditPostsAdapter::new("not a URL", "reditui-test/0.1");

    let error = adapter
        .list_new_posts(command())
        .expect_err("invalid base URL should be returned");

    assert!(error.message().contains("invalid Reddit base URL"));
}

#[test]
fn maps_non_success_http_status_to_application_error() {
    let server = TestServer::start(503, fixtures::http_error::BODY);
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let error = adapter
        .list_new_posts(command())
        .expect_err("HTTP failure should be returned");
    let _request = server.finish();

    assert!(error.message().contains("HTTP status 503"));
}

#[test]
fn maps_malformed_listing_json_to_application_error() {
    let server = TestServer::start(200, fixtures::malformed_listing::BODY);
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let error = adapter
        .list_new_posts(command())
        .expect_err("malformed JSON should be returned");
    let _request = server.finish();

    assert!(error.message().contains("decode Reddit listing JSON"));
}

#[test]
fn maps_domain_rejection_to_application_error() {
    let server = TestServer::start(200, fixtures::domain_mapping_rejection::BODY);
    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-test/0.1");

    let error = adapter
        .list_new_posts(command())
        .expect_err("domain mapping rejection should be returned");
    let _request = server.finish();

    assert!(error.message().contains("invalid Reddit post ID"));
}
