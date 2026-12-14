use std::{cell::RefCell, rc::Rc};

use reditui_application::{
    ListPostsPort, ListPostsRequest, ListPostsService, RedditPostsPortError,
};
use reditui_domain::{
    ListingCursor, Post, PostId, PostScore, PostTitle, SubredditFeed, SubredditName,
    SubredditPostsListed,
};

use super::common::fakes::{
    forwarding::ForwardingPort, outbound_error::OutboundErrorPort, success::SuccessPort,
};

struct Fixtures;

impl Fixtures {
    fn post() -> Post {
        Post::new(
            PostId::new("abc123".to_owned()).expect("valid post id"),
            PostTitle::new("A title".to_owned()).expect("valid post title"),
            "author".to_owned(),
            PostScore::new(-7),
            "https://example.test/post".to_owned(),
        )
    }

    fn feed(after: Option<&str>) -> SubredditFeed {
        let subreddit = SubredditName::new("rust".to_owned()).expect("valid subreddit");
        let mut feed = SubredditFeed::new(subreddit);
        let cursor = after.map(|value| ListingCursor::new(value.to_owned()).expect("valid cursor"));
        feed.record_listing(vec![Self::post()], cursor);
        feed
    }
}

#[test]
fn maps_domain_listing_event_to_response_dtos() {
    let commands = Rc::new(RefCell::new(Vec::new()));
    let event = SubredditPostsListed::new(Fixtures::feed(Some("response-after")));
    let service = ListPostsService::new(Box::new(SuccessPort::new(commands, event)));
    let request = ListPostsRequest::new("rust".to_owned(), 25, Some("request-after".to_owned()));

    let response = service.execute(request).expect("listing succeeds");
    let posts = response.posts();

    assert_eq!(posts.len(), 1);
    assert_eq!(posts[0].id(), "abc123");
    assert_eq!(posts[0].title(), "A title");
    assert_eq!(posts[0].author(), "author");
    assert_eq!(posts[0].score(), -7);
    assert_eq!(posts[0].url(), "https://example.test/post");
    assert_eq!(response.after(), Some("response-after"));
}

#[test]
fn forwards_request_values_to_the_outbound_command() {
    let commands = Rc::new(RefCell::new(Vec::new()));
    let service = ListPostsService::new(Box::new(ForwardingPort::new(
        commands.clone(),
        SubredditPostsListed::new(Fixtures::feed(None)),
    )));
    let request = ListPostsRequest::new("rust".to_owned(), 25, Some("request-after".to_owned()));

    service.execute(request).expect("listing succeeds");
    let recorded = commands.borrow();
    let command = recorded.first().expect("one command recorded");

    assert_eq!(recorded.len(), 1);
    assert_eq!(command.subreddit().as_str(), "rust");
    assert_eq!(command.limit(), 25);
    assert_eq!(
        command.after().map(ListingCursor::as_str),
        Some("request-after")
    );
}

#[test]
fn rejects_an_invalid_subreddit_before_calling_outbound_port() {
    let commands = Rc::new(RefCell::new(Vec::new()));
    let service = ListPostsService::new(Box::new(ForwardingPort::new(
        commands.clone(),
        SubredditPostsListed::new(Fixtures::feed(None)),
    )));
    let request = ListPostsRequest::new("   ".to_owned(), 25, None);

    let error = service
        .execute(request)
        .expect_err("empty subreddit is rejected");

    assert!(error.is_invalid_request());
    assert_eq!(commands.borrow().len(), 0);
}

#[test]
fn rejects_an_out_of_bounds_limit_before_calling_outbound_port() {
    let commands = Rc::new(RefCell::new(Vec::new()));
    let service = ListPostsService::new(Box::new(ForwardingPort::new(
        commands.clone(),
        SubredditPostsListed::new(Fixtures::feed(None)),
    )));
    let request = ListPostsRequest::new("rust".to_owned(), 101, None);

    let error = service
        .execute(request)
        .expect_err("limit above domain maximum is rejected");

    assert!(error.is_invalid_request());
    assert_eq!(commands.borrow().len(), 0);
}

#[test]
fn rejects_a_zero_limit_before_calling_outbound_port() {
    let commands = Rc::new(RefCell::new(Vec::new()));
    let service = ListPostsService::new(Box::new(ForwardingPort::new(
        commands.clone(),
        SubredditPostsListed::new(Fixtures::feed(None)),
    )));
    let request = ListPostsRequest::new("rust".to_owned(), 0, None);

    let error = service
        .execute(request)
        .expect_err("zero limit is rejected");

    assert!(error.is_invalid_request());
    assert_eq!(commands.borrow().len(), 0);
}

#[test]
fn maps_outbound_failure_to_application_error() {
    let commands = Rc::new(RefCell::new(Vec::new()));
    let outbound_error = RedditPostsPortError::new("reddit request failed");
    let service = ListPostsService::new(Box::new(OutboundErrorPort::new(
        commands.clone(),
        outbound_error,
    )));
    let request = ListPostsRequest::new("rust".to_owned(), 25, None);

    let error = service
        .execute(request)
        .expect_err("outbound failure propagates");

    assert!(error.is_outbound_failure());
    assert_eq!(error.message(), "reddit request failed");
    assert_eq!(commands.borrow().len(), 1);
}
