use httpmock::{Mock, MockServer};
use reditui_infrastructure::{RedditApiConfig, RedditAuthAdapter};

use super::common::fixture_path;

#[test]
fn builds_authorization_url_with_state_and_read_scopes() {
    let adapter = RedditAuthAdapter::new(RedditApiConfig::new(
        "https://www.reddit.com",
        "reditui-test/0.1",
    ));

    let request = adapter
        .begin_authentication("client-id", "http://127.0.0.1:8765/callback")
        .expect("authorization request should be built");
    let url = reqwest::Url::parse(request.url()).expect("authorization URL is valid");

    assert_eq!(url.path(), "/api/v1/authorize");
    assert_eq!(
        url.query_pairs()
            .find(|(key, _)| key == "client_id")
            .expect("client ID query")
            .1,
        "client-id"
    );
    assert_eq!(
        url.query_pairs()
            .find(|(key, _)| key == "response_type")
            .expect("response type query")
            .1,
        "code"
    );
    assert_eq!(
        url.query_pairs()
            .find(|(key, _)| key == "scope")
            .expect("scope query")
            .1,
        "identity read"
    );
    assert!(!request.state().is_empty());
}

#[test]
fn defaults_oauth_base_and_preserves_auth_base_path() {
    let default_config = RedditApiConfig::new("https://www.reddit.com", "reditui-test/0.1");
    assert_eq!(default_config.oauth_base_url(), "https://oauth.reddit.com");

    let adapter = RedditAuthAdapter::new(
        RedditApiConfig::new("https://www.reddit.com/base/", "reditui-test/0.1")
            .with_oauth_base_url("https://oauth.reddit.com/api/"),
    );
    let request = adapter
        .begin_authentication("client-id", "http://127.0.0.1:8765/callback")
        .expect("authorization request should be built");
    let url = reqwest::Url::parse(request.url()).expect("authorization URL is valid");

    assert_eq!(url.path(), "/base/api/v1/authorize");
}

#[test]
fn exchanges_code_fetches_identity_and_returns_session() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("oauth_token_and_identity.yaml"));
    let config = RedditApiConfig::new(server.base_url(), "reditui-test/0.1")
        .with_oauth_base_url(server.base_url());
    let adapter = RedditAuthAdapter::new(config);
    let request = adapter
        .begin_authentication("client-id", "http://127.0.0.1:8765/callback")
        .expect("authorization request should be built");
    let state = request.state().to_owned();

    let session = adapter
        .complete_authentication(request, "authorization-code", &state)
        .expect("token exchange should succeed");

    assert_eq!(session.username(), "alice");
    assert_eq!(session.session().access_token(), "access-token");
    assert_eq!(session.session().refresh_token(), Some("refresh-token"));
    assert_eq!(Mock::new(playback.ids[0], &server).calls(), 1);
    assert_eq!(Mock::new(playback.ids[1], &server).calls(), 1);
}

#[test]
fn rejects_wrong_state_before_token_exchange() {
    let server = MockServer::start();
    let playback = server.playback(fixture_path("no_request.yaml"));
    let config = RedditApiConfig::new(server.base_url(), "reditui-test/0.1");
    let adapter = RedditAuthAdapter::new(config);
    let request = adapter
        .begin_authentication("client-id", "http://127.0.0.1:8765/callback")
        .expect("authorization request should be built");

    let error = adapter
        .complete_authentication(request, "authorization-code", "wrong-state")
        .err()
        .expect("wrong state should be rejected");

    assert!(error.message().contains("OAuth state mismatch"));
    assert_eq!(Mock::new(playback.ids[0], &server).calls(), 0);
}
