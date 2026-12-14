use reditui_application::{
    GetPostDetailsPort, GetPostDetailsService, ListPostsPort, ListPostsService,
};

use crate::{
    AuthenticatedSession, OAuthAuthorizationRequest, RedditApiConfig, RedditAuthAdapter,
    RedditAuthenticationError, RedditPostsAdapter, RedditSession,
};

pub struct ApplicationContainer {
    reddit_posts_adapter: RedditPostsAdapter,
    reddit_post_details_adapter: RedditPostsAdapter,
    reddit_auth_adapter: RedditAuthAdapter,
}

impl ApplicationContainer {
    pub fn new(config: RedditApiConfig) -> Self {
        let auth_adapter = RedditAuthAdapter::new(config.clone());
        let posts_adapter = RedditPostsAdapter::with_session(config.clone(), None);
        let post_details_adapter = RedditPostsAdapter::with_session(config, None);
        Self {
            reddit_posts_adapter: posts_adapter,
            reddit_post_details_adapter: post_details_adapter,
            reddit_auth_adapter: auth_adapter,
        }
    }

    pub fn begin_authentication(
        &self,
        client_id: impl Into<String>,
        redirect_uri: impl Into<String>,
    ) -> Result<OAuthAuthorizationRequest, RedditAuthenticationError> {
        self.reddit_auth_adapter
            .begin_authentication(client_id, redirect_uri)
    }

    pub fn complete_authentication(
        &self,
        request: OAuthAuthorizationRequest,
        code: impl Into<String>,
        state: &str,
    ) -> Result<AuthenticatedSession, RedditAuthenticationError> {
        self.reddit_auth_adapter
            .complete_authentication(request, code, state)
    }

    pub fn with_authenticated_session(mut self, session: &RedditSession) -> Self {
        self.reddit_posts_adapter = self
            .reddit_posts_adapter
            .with_authenticated_session(session);
        self.reddit_post_details_adapter = self
            .reddit_post_details_adapter
            .with_authenticated_session(session);
        self
    }

    pub fn list_posts_port(self) -> Box<dyn ListPostsPort> {
        Box::new(ListPostsService::new(Box::new(self.reddit_posts_adapter)))
    }

    pub fn list_posts_port_with_session(self, session: &RedditSession) -> Box<dyn ListPostsPort> {
        let adapter = self
            .reddit_posts_adapter
            .with_authenticated_session(session);
        Box::new(ListPostsService::new(Box::new(adapter)))
    }
    pub fn post_details_port(self) -> Box<dyn GetPostDetailsPort> {
        Box::new(GetPostDetailsService::new(Box::new(
            self.reddit_post_details_adapter,
        )))
    }

    pub fn application_ports(self) -> (Box<dyn ListPostsPort>, Box<dyn GetPostDetailsPort>) {
        let list_posts_port = Box::new(ListPostsService::new(Box::new(self.reddit_posts_adapter)));
        let post_details_port = Box::new(GetPostDetailsService::new(Box::new(
            self.reddit_post_details_adapter,
        )));
        (list_posts_port, post_details_port)
    }
}
