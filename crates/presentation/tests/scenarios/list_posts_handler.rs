use std::{cell::RefCell, rc::Rc};

use reditui_application::{ListPostsError, ListPostsRequest, ListPostsResponse, PostResponse};
use reditui_presentation::ListPostsHandler;

use crate::presentation_tests::common::fakes::{error::ErrorPort, forwarding::ForwardingPort};

#[test]
fn forwards_request_to_the_inbound_port() {
    let requests = Rc::new(RefCell::new(Vec::new()));
    let response = ListPostsResponse::new(Vec::new(), None);
    let handler = ListPostsHandler::new(Box::new(ForwardingPort::new(requests.clone(), response)));
    let request = ListPostsRequest::new("rust".to_owned(), 25, Some("after".to_owned()));

    handler.handle(request.clone()).expect("request succeeds");

    assert_eq!(requests.borrow().as_slice(), &[request]);
}

#[test]
fn returns_the_inbound_port_response() {
    let requests = Rc::new(RefCell::new(Vec::new()));
    let response = ListPostsResponse::new(
        vec![PostResponse::new(
            "abc123".to_owned(),
            "A title".to_owned(),
            "author".to_owned(),
            42,
            "https://example.test/posts/abc123".to_owned(),
        )],
        Some("next".to_owned()),
    );
    let handler = ListPostsHandler::new(Box::new(ForwardingPort::new(requests, response.clone())));

    let actual = handler
        .handle(ListPostsRequest::new("rust".to_owned(), 25, None))
        .expect("request succeeds");

    assert_eq!(actual, response);
}

#[test]
fn propagates_an_inbound_port_error() {
    let expected = ListPostsError::outbound_failure("request failed");
    let handler = ListPostsHandler::new(Box::new(ErrorPort::new(expected.clone())));

    let actual = handler
        .handle(ListPostsRequest::new("rust".to_owned(), 25, None))
        .expect_err("inbound error propagates");

    assert_eq!(actual, expected);
}
