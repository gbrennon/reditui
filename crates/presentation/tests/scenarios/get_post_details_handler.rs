use std::{cell::RefCell, rc::Rc};

use reditui_application::{
    CommentResponse, GetPostDetailsRequest, ListPostsError, PostDetailsResponse, PostResponse,
};
use reditui_presentation::GetPostDetailsHandler;

use crate::presentation_tests::common::fakes::{
    details_error::DetailsErrorPort, details_forwarding::DetailsForwardingPort,
};

fn response() -> PostDetailsResponse {
    PostDetailsResponse::new(
        PostResponse::new(
            "abc123".to_owned(),
            "A title".to_owned(),
            "author".to_owned(),
            42,
            "https://example.test/posts/abc123".to_owned(),
        ),
        "Post body".to_owned(),
        vec![CommentResponse::new(
            "commenter".to_owned(),
            7,
            "A comment".to_owned(),
        )],
    )
}

#[test]
fn forwards_request_to_the_inbound_port() {
    let requests = Rc::new(RefCell::new(Vec::new()));
    let handler = GetPostDetailsHandler::new(Box::new(DetailsForwardingPort::new(
        requests.clone(),
        response(),
    )));
    let request = GetPostDetailsRequest::new("rust".to_owned(), "abc123".to_owned());

    handler.handle(request.clone()).expect("request succeeds");

    assert_eq!(requests.borrow().as_slice(), &[request]);
}

#[test]
fn returns_the_inbound_port_response() {
    let response = response();
    let handler = GetPostDetailsHandler::new(Box::new(DetailsForwardingPort::new(
        Rc::new(RefCell::new(Vec::new())),
        response.clone(),
    )));

    let actual = handler
        .handle(GetPostDetailsRequest::new(
            "rust".to_owned(),
            "abc123".to_owned(),
        ))
        .expect("request succeeds");

    assert_eq!(actual, response);
}

#[test]
fn propagates_an_inbound_port_error() {
    let expected = ListPostsError::outbound_failure("request failed");
    let handler = GetPostDetailsHandler::new(Box::new(DetailsErrorPort::new(expected.clone())));

    let actual = handler
        .handle(GetPostDetailsRequest::new(
            "rust".to_owned(),
            "abc123".to_owned(),
        ))
        .expect_err("inbound error propagates");

    assert_eq!(actual, expected);
}
