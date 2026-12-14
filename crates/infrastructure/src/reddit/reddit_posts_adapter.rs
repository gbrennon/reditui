use reditui_application::{RedditPostDetailsPort, RedditPostsPort, RedditPostsPortError};
use reditui_domain::{
    Comment, GetPostDetailsCommand, ListNewPostsCommand, ListingCursor, Post, PostDetails, PostId,
    PostScore, PostTitle, SubredditFeed, SubredditPostsListed,
};
use reqwest::{
    Url,
    blocking::Client,
    header::{AUTHORIZATION, USER_AGENT},
};
use serde_json::Value;

use crate::{auth::RedditSession, config::RedditApiConfig};

use super::response::{CommentData, CommentListingResponse, ListingChild, ListingResponse};

pub struct RedditPostsAdapter {
    client: Client,
    config: RedditApiConfig,
    session: Option<RedditSession>,
}

impl RedditPostsAdapter {
    pub fn new(base_url: impl Into<String>, user_agent: impl Into<String>) -> Self {
        Self::with_session(RedditApiConfig::new(base_url, user_agent), None)
    }

    pub fn with_session(config: RedditApiConfig, session: Option<RedditSession>) -> Self {
        Self {
            client: Client::new(),
            config,
            session,
        }
    }

    pub fn with_authenticated_session(mut self, session: &RedditSession) -> Self {
        self.session = Some(session.clone());
        self
    }

    fn listing_url(
        &self,
        command: &ListNewPostsCommand,
        base_url_value: &str,
    ) -> Result<Url, RedditPostsPortError> {
        if matches!(command.subreddit().as_str(), "." | "..") {
            return Err(RedditPostsPortError::new(
                "subreddit name cannot be represented safely in a URL path",
            ));
        }

        let mut base_url = Url::parse(base_url_value).map_err(|error| {
            RedditPostsPortError::new(format!("invalid Reddit base URL: {error}"))
        })?;
        let base_query = base_url.query().map(str::to_owned);
        base_url.set_query(None);
        base_url.set_fragment(None);
        base_url.path_segments_mut().map_err(|()| {
            RedditPostsPortError::new("Reddit base URL cannot be used to construct a listing path")
        })?;

        let base = base_url.as_str().trim_end_matches('/');
        let encoded_subreddit = Self::encode_path_segment(command.subreddit().as_str());
        let listing_url = format!("{base}/r/{encoded_subreddit}/new.json");
        let mut url = Url::parse(&listing_url).map_err(|error| {
            RedditPostsPortError::new(format!("invalid Reddit listing URL: {error}"))
        })?;
        if let Some(query) = base_query.as_deref() {
            url.set_query(Some(query));
        }
        Ok(url)
    }

    fn details_url(
        &self,
        command: &GetPostDetailsCommand,
        base_url_value: &str,
    ) -> Result<Url, RedditPostsPortError> {
        if matches!(command.subreddit().as_str(), "." | "..") {
            return Err(RedditPostsPortError::new(
                "subreddit name cannot be represented safely in a URL path",
            ));
        }

        let mut base_url = Url::parse(base_url_value).map_err(|error| {
            RedditPostsPortError::new(format!("invalid Reddit base URL: {error}"))
        })?;
        let base_query = base_url.query().map(str::to_owned);
        base_url.set_query(None);
        base_url.set_fragment(None);
        base_url.path_segments_mut().map_err(|()| {
            RedditPostsPortError::new("Reddit base URL cannot be used to construct a details path")
        })?;

        let base = base_url.as_str().trim_end_matches('/');
        let encoded_subreddit = Self::encode_path_segment(command.subreddit().as_str());
        let encoded_post_id = Self::encode_path_segment(command.post_id().as_str());
        let details_url = format!("{base}/r/{encoded_subreddit}/comments/{encoded_post_id}.json");
        let mut url = Url::parse(&details_url).map_err(|error| {
            RedditPostsPortError::new(format!("invalid Reddit details URL: {error}"))
        })?;
        if let Some(query) = base_query.as_deref() {
            url.set_query(Some(query));
        }
        Ok(url)
    }

    fn encode_path_segment(value: &str) -> String {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        let mut encoded = String::with_capacity(value.len());
        for byte in value.bytes() {
            if matches!(
                byte,
                b'A'..=b'Z'
                    | b'a'..=b'z'
                    | b'0'..=b'9'
                    | b'-'
                    | b'_'
                    | b'.'
                    | b'~'
            ) {
                encoded.push(byte as char);
            } else {
                encoded.push('%');
                encoded.push(HEX[(byte >> 4) as usize] as char);
                encoded.push(HEX[(byte & 0x0F) as usize] as char);
            }
        }
        encoded
    }

    fn map_listing(
        &self,
        command: &ListNewPostsCommand,
        listing: ListingResponse,
    ) -> Result<SubredditPostsListed, RedditPostsPortError> {
        let data = listing.data();
        let posts = data
            .children()
            .iter()
            .map(Self::map_post)
            .collect::<Result<Vec<_>, _>>()?;
        let after = data
            .after()
            .map(str::to_owned)
            .map(ListingCursor::new)
            .transpose()
            .map_err(|error| Self::domain_mapping_error("listing cursor", error))?;
        let mut feed = SubredditFeed::new(command.subreddit().clone());
        feed.record_listing(posts, after);

        Ok(SubredditPostsListed::new(feed))
    }

    fn map_post(child: &ListingChild) -> Result<Post, RedditPostsPortError> {
        let data = child.data();
        let id = PostId::new(data.id().to_owned())
            .map_err(|error| Self::domain_mapping_error("post ID", error))?;
        let title = PostTitle::new(data.title().to_owned())
            .map_err(|error| Self::domain_mapping_error("post title", error))?;

        Ok(Post::new(
            id,
            title,
            data.author().unwrap_or("[deleted]").to_owned(),
            PostScore::new(data.score()),
            data.url().to_owned(),
        ))
    }

    fn domain_mapping_error(field: &str, error: impl std::fmt::Display) -> RedditPostsPortError {
        RedditPostsPortError::new(format!("invalid Reddit {field}: {error}"))
    }
    fn map_details(&self, payload: [Value; 2]) -> Result<PostDetails, RedditPostsPortError> {
        let [post_value, comments_value] = payload;
        let post_listing =
            serde_json::from_value::<ListingResponse>(post_value).map_err(|error| {
                RedditPostsPortError::new(format!(
                    "failed to decode Reddit post details JSON: {error}"
                ))
            })?;
        let comments_listing = serde_json::from_value::<CommentListingResponse>(comments_value)
            .map_err(|error| {
                RedditPostsPortError::new(format!("failed to decode Reddit comments JSON: {error}"))
            })?;
        let post_child =
            post_listing.data().children().first().ok_or_else(|| {
                RedditPostsPortError::new("Reddit post details response had no post")
            })?;
        let post = Self::map_post(post_child)?;
        let comments = comments_listing
            .data()
            .children()
            .iter()
            .filter(|child| child.kind() == "t1")
            .map(|child| Self::map_comment(child.data()))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(PostDetails::new(
            post,
            post_child.data().selftext().to_owned(),
            comments,
        ))
    }

    fn map_comment(data: &CommentData) -> Result<Comment, RedditPostsPortError> {
        let author = data
            .author()
            .ok_or_else(|| RedditPostsPortError::new("Reddit comment is missing an author"))?;
        let score = data
            .score()
            .ok_or_else(|| RedditPostsPortError::new("Reddit comment is missing a score"))?;
        let body = data
            .body()
            .ok_or_else(|| RedditPostsPortError::new("Reddit comment is missing a body"))?;

        Ok(Comment::new(
            author.to_owned(),
            PostScore::new(score),
            body.to_owned(),
        ))
    }
}

impl RedditPostsPort for RedditPostsAdapter {
    fn list_new_posts(
        &self,
        command: ListNewPostsCommand,
    ) -> Result<SubredditPostsListed, RedditPostsPortError> {
        if self.session.as_ref().is_some_and(RedditSession::is_expired) {
            return Err(RedditPostsPortError::new(
                "Reddit session expired; run authentication again",
            ));
        }

        let base_url = self
            .session
            .as_ref()
            .map(|_| self.config.oauth_base_url())
            .unwrap_or_else(|| self.config.base_url());
        let mut request = self
            .client
            .get(self.listing_url(&command, base_url)?)
            .header(USER_AGENT, self.config.user_agent())
            .query(&[("limit", command.limit())]);
        if let Some(session) = &self.session {
            request = request.header(AUTHORIZATION, format!("Bearer {}", session.access_token()));
        }
        if let Some(after) = command.after() {
            request = request.query(&[("after", after.as_str())]);
        }

        let response = request.send().map_err(|error| {
            RedditPostsPortError::new(format!("Reddit listing request failed: {error}"))
        })?;
        let status = response.status();
        if !status.is_success() {
            return Err(RedditPostsPortError::new(format!(
                "Reddit listing request returned HTTP status {status}"
            )));
        }

        let listing = response.json::<ListingResponse>().map_err(|error| {
            RedditPostsPortError::new(format!("failed to decode Reddit listing JSON: {error}"))
        })?;

        self.map_listing(&command, listing)
    }
}
impl RedditPostDetailsPort for RedditPostsAdapter {
    fn get_post_details(
        &self,
        command: GetPostDetailsCommand,
    ) -> Result<PostDetails, RedditPostsPortError> {
        if self.session.as_ref().is_some_and(RedditSession::is_expired) {
            return Err(RedditPostsPortError::new(
                "Reddit session expired; run authentication again",
            ));
        }

        let base_url = self
            .session
            .as_ref()
            .map(|_| self.config.oauth_base_url())
            .unwrap_or_else(|| self.config.base_url());
        let mut request = self
            .client
            .get(self.details_url(&command, base_url)?)
            .header(USER_AGENT, self.config.user_agent())
            .query(&[("depth", 1), ("limit", 100)]);
        if let Some(session) = &self.session {
            request = request.header(AUTHORIZATION, format!("Bearer {}", session.access_token()));
        }

        let response = request.send().map_err(|error| {
            RedditPostsPortError::new(format!("Reddit details request failed: {error}"))
        })?;
        let status = response.status();
        if !status.is_success() {
            return Err(RedditPostsPortError::new(format!(
                "Reddit details request returned HTTP status {status}"
            )));
        }

        let payload = response.json::<[Value; 2]>().map_err(|error| {
            RedditPostsPortError::new(format!(
                "failed to decode Reddit post details JSON: {error}"
            ))
        })?;

        self.map_details(payload)
    }
}
