use std::fs;

use httpmock::MockServer;
use reditui_application::RedditPostsPort;
use reditui_domain::{ListNewPostsCommand, SubredditName};
use reditui_infrastructure::RedditPostsAdapter;

use super::common::fixture_path;

#[test]
#[ignore = "manual fixture capture only; requires live Reddit network"]
fn record_fixture() {
    let server = MockServer::start();
    let recording = server.record(|rule| {
        rule.filter(|when| {
            when.any_request();
        });
    });
    server.forward_to("https://www.reddit.com", |rule| {
        rule.filter(|when| {
            when.any_request();
        });
    });

    let adapter = RedditPostsAdapter::new(server.base_url(), "reditui-manual-capture/0.1");
    let command = ListNewPostsCommand::new(
        SubredditName::new("rust".to_owned()).expect("valid subreddit"),
        25,
        None,
    )
    .expect("valid listing command");
    adapter
        .list_new_posts(command)
        .expect("live Reddit listing should be captured");

    let bytes = recording
        .export()
        .expect("recording should export")
        .expect("recording should contain a response");
    fs::write(fixture_path("recorded_live_listing.yaml"), bytes)
        .expect("recorded fixture should be written");
}
