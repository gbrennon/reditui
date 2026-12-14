use std::{cell::RefCell, rc::Rc};

use reditui_application::{
    GetPostDetailsPort, GetPostDetailsRequest, GetPostDetailsService, RedditPostsPortError,
};
use reditui_domain::{Comment, Post, PostDetails, PostId, PostScore, PostTitle};

use super::common::fakes::{
    post_details_error::PostDetailsErrorPort, post_details_forwarding::PostDetailsForwardingPort,
};

fn details() -> PostDetails {
    let post = Post::new(
        PostId::new("abc123".to_owned()).expect("valid id"),
        PostTitle::new("A title".to_owned()).expect("valid title"),
        "author".to_owned(),
        PostScore::new(-7),
        "https://reddit.com/r/rust/comments/abc123".to_owned(),
    );
    let comment = Comment::new(
        "commenter".to_owned(),
        PostScore::new(2),
        "A comment".to_owned(),
    );

    PostDetails::new(post, "Post body".to_owned(), vec![comment])
}

#[test]
fn maps_domain_details_to_response_dtos() {
    let commands = Rc::new(RefCell::new(Vec::new()));
    let service = GetPostDetailsService::new(Box::new(PostDetailsForwardingPort::new(
        commands,
        details(),
    )));

    let response = service
        .execute(GetPostDetailsRequest::new(
            "rust".to_owned(),
            "abc123".to_owned(),
        ))
        .expect("details succeed");

    assert_eq!(response.post().id(), "abc123");
    assert_eq!(response.post().title(), "A title");
    assert_eq!(response.body(), "Post body");
    assert_eq!(response.comments()[0].author(), "commenter");
    assert_eq!(response.comments()[0].score(), 2);
    assert_eq!(response.comments()[0].body(), "A comment");
}

#[test]
fn forwards_request_values_to_the_outbound_command() {
    let commands = Rc::new(RefCell::new(Vec::new()));
    let service = GetPostDetailsService::new(Box::new(PostDetailsForwardingPort::new(
        commands.clone(),
        details(),
    )));

    service
        .execute(GetPostDetailsRequest::new(
            "rust".to_owned(),
            "abc123".to_owned(),
        ))
        .expect("details succeed");

    let recorded = commands.borrow();
    let command = recorded.first().expect("one command recorded");
    assert_eq!(recorded.len(), 1);
    assert_eq!(command.subreddit().as_str(), "rust");
    assert_eq!(command.post_id().as_str(), "abc123");
}

#[test]
fn rejects_invalid_identity_before_calling_outbound_port() {
    let commands = Rc::new(RefCell::new(Vec::new()));
    let service = GetPostDetailsService::new(Box::new(PostDetailsForwardingPort::new(
        commands.clone(),
        details(),
    )));

    let error = service
        .execute(GetPostDetailsRequest::new(
            " ".to_owned(),
            "abc123".to_owned(),
        ))
        .expect_err("empty subreddit is rejected");

    assert!(error.is_invalid_request());
    assert!(commands.borrow().is_empty());
}

#[test]
fn maps_outbound_failure_to_application_error() {
    let commands = Rc::new(RefCell::new(Vec::new()));
    let service = GetPostDetailsService::new(Box::new(PostDetailsErrorPort::new(
        commands.clone(),
        RedditPostsPortError::new("details request failed"),
    )));

    let error = service
        .execute(GetPostDetailsRequest::new(
            "rust".to_owned(),
            "abc123".to_owned(),
        ))
        .expect_err("outbound failure propagates");

    assert!(error.is_outbound_failure());
    assert_eq!(error.message(), "details request failed");
    assert_eq!(commands.borrow().len(), 1);
}
