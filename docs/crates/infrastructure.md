# Infrastructure layer

Navigation: [user guide](../../README.md) · [domain](domain.md) · [application](application.md) ·
[presentation](presentation.md)

`reditui-infrastructure` adapts application and domain contracts to Reddit's HTTP API. It owns
HTTP transport, URL construction, JSON decoding, configuration, and dependency injection. Inner
layers never expose `reqwest`, `serde`, or Reddit wire types.

## Adapter boundary

`RedditPostsAdapter` implements the application outbound port:

```rust
fn list_new_posts(
    &self,
    command: ListNewPostsCommand,
) -> Result<SubredditPostsListed, RedditPostsPortError>
```

The constructor receives a base URL and user-agent, then creates a private blocking
`reqwest::Client`. The adapter requests `/r/{subreddit}/new.json` with `limit` and optional `after`
parameters, maps each child into domain values, and returns `SubredditPostsListed`.

Transport, status, JSON, URL, and domain-construction failures become
`RedditPostsPortError`. No reqwest response, URL, or Reddit wire value crosses the port.

## Configuration and safety

`RedditApiConfig` stores private base URL and user-agent strings with read-only accessors. URL
construction preserves a base path/query, removes fragments, trims the trailing slash, and appends
the listing path. The subreddit is encoded as one path segment, so reserved characters are safe.

Names equal to `.` or `..` are rejected before HTTP. Other dotted names, including `rust.foo`, are
allowed and tested after request-path decoding.

## Private wire models

The response module contains private, one-struct-per-file serde models:

- `ListingResponse` contains `ListingData`.
- `ListingData` contains `after` and children.
- `ListingChild` contains `PostData`.
- `PostData` contains ID, title, author, score, and URL.

Only the adapter mapper uses these types. Application and domain APIs expose their own contracts.

## Dependency-injection construction

`ApplicationContainer::new` accepts `RedditApiConfig`, constructs the adapter, and owns it.
`list_posts_port(self)` injects the adapter into `ListPostsService` and returns
`Box<dyn ListPostsPort>`. Presentation consumes that inbound port and does not construct HTTP.

```text
presentation -> application inbound port
infrastructure adapter -> application outbound port -> domain
```

## Deterministic tests

Infrastructure integration tests live under `crates/infrastructure/tests/`. Normal tests use
`httpmock` playback with checked-in YAML fixtures; they do not call Reddit or require credentials.
Strict matchers verify method, path, query parameters, and user-agent. The scenarios cover:

- successful listing and cursor mapping;
- query/path encoding and dot-only name rejection;
- invalid base URLs and HTTP 503 responses;
- malformed JSON and domain mapping failures; and
- `ApplicationContainer` composition through the application inbound port.

`record_fixture` is an explicit ignored test for manual cassette capture. It may forward to
`https://www.reddit.com`, exports a fixture, and is never part of normal verification.

## Authentication status

The current adapter is anonymous and does not attach OAuth tokens. Reddit's current Data API
guidance requires registered OAuth authentication and warns that unidentified clients may be
throttled or blocked. Authentication is a later feature, not a hidden fallback in this adapter.

## Official references

- [Reddit API](https://www.reddit.com/dev/api/)
- [Reddit Data API wiki][data-api-wiki]
- [Developer Platform and Data API access][data-api-access]

[data-api-wiki]: https://support.reddithelp.com/hc/en-us/articles/16160319875092-Reddit-Data-API-Wiki
[data-api-access]: https://support.reddithelp.com/hc/en-us/articles/14945211791892-Developer-Platform-Accessing-Reddit-Data
