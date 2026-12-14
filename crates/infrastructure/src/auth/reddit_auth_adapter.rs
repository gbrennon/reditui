use rand::random;
use reqwest::{
    Url,
    blocking::Client,
    header::{AUTHORIZATION, USER_AGENT},
};

use crate::config::RedditApiConfig;

use super::{
    AuthenticatedSession, OAuthAuthorizationRequest, RedditAuthenticationError, RedditSession,
    response::{MeResponse, TokenResponse},
};

pub struct RedditAuthAdapter {
    client: Client,
    config: RedditApiConfig,
}

impl RedditAuthAdapter {
    pub fn new(config: RedditApiConfig) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    pub fn begin_authentication(
        &self,
        client_id: impl Into<String>,
        redirect_uri: impl Into<String>,
    ) -> Result<OAuthAuthorizationRequest, RedditAuthenticationError> {
        let client_id = client_id.into();
        let redirect_uri = redirect_uri.into();
        if client_id.trim().is_empty() {
            return Err(RedditAuthenticationError::new(
                "Reddit client ID cannot be empty",
            ));
        }
        if redirect_uri.trim().is_empty() {
            return Err(RedditAuthenticationError::new(
                "OAuth redirect URI cannot be empty",
            ));
        }

        let state = Self::state();
        let mut url = Self::endpoint(self.config.base_url(), "/api/v1/authorize")?;
        url.query_pairs_mut()
            .append_pair("client_id", &client_id)
            .append_pair("response_type", "code")
            .append_pair("state", &state)
            .append_pair("redirect_uri", &redirect_uri)
            .append_pair("duration", "permanent")
            .append_pair("scope", "identity read");

        Ok(OAuthAuthorizationRequest::new(
            client_id,
            redirect_uri,
            state,
            url.to_string(),
        ))
    }

    pub fn complete_authentication(
        &self,
        request: OAuthAuthorizationRequest,
        code: impl Into<String>,
        state: &str,
    ) -> Result<AuthenticatedSession, RedditAuthenticationError> {
        if request.state() != state {
            return Err(RedditAuthenticationError::new("OAuth state mismatch"));
        }
        let code = code.into();
        if code.trim().is_empty() {
            return Err(RedditAuthenticationError::new(
                "OAuth authorization code cannot be empty",
            ));
        }

        let token = self.exchange_code(&request, &code)?;
        let session = RedditSession::new(
            token.access_token(),
            token.refresh_token().map(str::to_owned),
            token.expires_in(),
        );
        let user = self.fetch_identity(&session)?;
        Ok(AuthenticatedSession::new(user.name(), session))
    }

    fn exchange_code(
        &self,
        request: &OAuthAuthorizationRequest,
        code: &str,
    ) -> Result<TokenResponse, RedditAuthenticationError> {
        let url = Self::endpoint(self.config.base_url(), "/api/v1/access_token")?;
        let response = self
            .client
            .post(url)
            .basic_auth(request.client_id(), Some(""))
            .header(USER_AGENT, self.config.user_agent())
            .form(&[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", request.redirect_uri()),
            ])
            .send()
            .map_err(|error| {
                RedditAuthenticationError::new(format!("Reddit token request failed: {error}"))
            })?;
        let status = response.status();
        if !status.is_success() {
            return Err(RedditAuthenticationError::new(format!(
                "Reddit token request returned HTTP status {status}"
            )));
        }

        let token = response.json::<TokenResponse>().map_err(|error| {
            RedditAuthenticationError::new(format!("failed to decode Reddit token JSON: {error}"))
        })?;
        if !token.token_type().eq_ignore_ascii_case("bearer") {
            return Err(RedditAuthenticationError::new(
                "Reddit token response did not return a bearer token",
            ));
        }
        Ok(token)
    }

    fn fetch_identity(
        &self,
        session: &RedditSession,
    ) -> Result<MeResponse, RedditAuthenticationError> {
        let url = Self::endpoint(self.config.oauth_base_url(), "/api/v1/me")?;
        let response = self
            .client
            .get(url)
            .header(AUTHORIZATION, format!("Bearer {}", session.access_token()))
            .header(USER_AGENT, self.config.user_agent())
            .send()
            .map_err(|error| {
                RedditAuthenticationError::new(format!("Reddit identity request failed: {error}"))
            })?;
        let status = response.status();
        if !status.is_success() {
            return Err(RedditAuthenticationError::new(format!(
                "Reddit identity request returned HTTP status {status}"
            )));
        }
        response.json::<MeResponse>().map_err(|error| {
            RedditAuthenticationError::new(format!(
                "failed to decode Reddit identity JSON: {error}"
            ))
        })
    }

    fn endpoint(base_url: &str, path: &str) -> Result<Url, RedditAuthenticationError> {
        let mut url = Url::parse(base_url).map_err(|error| {
            RedditAuthenticationError::new(format!("invalid Reddit base URL: {error}"))
        })?;
        let base_path = url.path().trim_end_matches('/');
        let endpoint_path = if base_path.is_empty() {
            path.to_owned()
        } else {
            format!("{base_path}{path}")
        };
        url.set_path(&endpoint_path);
        url.set_query(None);
        url.set_fragment(None);
        Ok(url)
    }

    fn state() -> String {
        let bytes: [u8; 32] = random();
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}
