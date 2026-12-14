# Infrastructure layer

The `reditui-infrastructure` crate adapts the application and domain contracts to Reddit's
HTTP API. It owns HTTP transport, URL construction, JSON decoding, and dependency-injection
composition. The application and domain crates remain independent of these implementation details:
application/domain APIs do not expose `reqwest`, `serde`, or Reddit wire types.

## Adapter boundary

`RedditPostsAdapter` implements the application outbound `RedditPostsPort` contract:

```rust
fn list_new_posts(
    &self,
    command: ListNewPostsCommand,
) -> Result<SubredditPostsListed, RedditPostsPortError>
```

The adapter accepts primitive base-URL and user-agent values in its constructor, creates a private
blocking `reqwest::blocking::Client`, and translates the domain command into a Reddit listing
request. It appends `/r/{subreddit}/new.json` to the configured base URL, sends the configured
`User-Agent`, and passes `limit` plus an optional `after` cursor as query parameters. A successful
response becomes domain `Post` values inside a `SubredditFeed`, returned in a
`SubredditPostsListed` event. A missing Reddit author is represented as `[deleted]` during mapping.

Transport failures, non-success HTTP statuses, malformed listing JSON, invalid base URLs, and
failures while constructing domain values are converted to the application-owned
`RedditPostsPortError`. No `reqwest::Error`, `reqwest::Url`, response object, or Reddit-specific
wire value crosses the outbound port.

## `RedditApiConfig`

`RedditApiConfig` stores a private base URL and user-agent string. `new` accepts values convertible
to `String`; `base_url` and `user_agent` provide read-only access. The adapter and composition
container use these accessors rather than exposing mutable configuration fields or transport
objects.

The base URL may include a path prefix and query string. URL construction removes a fragment,
retains the base query, trims the trailing slash, and then appends the listing path. Each subreddit
is encoded as one URL path segment: reserved characters such as `/` are percent-encoded, while a
valid dotted name such as `rust.foo` remains a single segment.

### Dot-only subreddit safety

A subreddit whose entire name is `.` or `..` is rejected before any HTTP request is sent. These
segments have URL path semantics that could resolve to the current or parent directory, so the
adapter returns a `RedditPostsPortError` stating that the name cannot be represented safely in a
URL path. Other names containing dots are allowed and are tested after request-path decoding; this
policy is intentionally limited to the two dot-only segments.

## Private wire DTOs

The Reddit response shape is represented by four private, one-struct-per-file wire types under
`reddit/response/`:

- `ListingResponse` contains `ListingData`.
- `ListingData` contains the optional `after` cursor and listing children.
- `ListingChild` contains `PostData`.
- `PostData` contains the Reddit post ID, title, optional author, score, and URL.

These types derive `serde::Deserialize`, expose only `pub(crate)` accessors, and are used only by
the adapter's response mapper. The response module itself is crate-private. JSON and wire DTOs are
therefore isolated inside infrastructure; application/domain APIs expose their own DTOs, commands,
events, and errors rather than `serde` types or Reddit response structs.

## Dependency-injection construction

`ApplicationContainer` is the infrastructure composition seam. `ApplicationContainer::new` takes a
`RedditApiConfig`, constructs a `RedditPostsAdapter` from its accessors, and owns that adapter.
`list_posts_port(self)` injects the adapter into `ListPostsService` behind the application
`RedditPostsPort` outbound contract, then returns the service as `Box<dyn ListPostsPort>`.

Consequently, presentation code consumes only the application inbound port. It does not construct
an HTTP client, depend on wire DTOs, or expose infrastructure implementation types through
application/domain APIs. The dependency direction remains inward:

```text
presentation -> application inbound port
infrastructure adapter -> application outbound port -> domain
```

The infrastructure manifest depends on the workspace `reditui-application` and `reditui-domain`
crates plus infrastructure-only `reqwest`, `serde`, and `serde_json` dependencies. Those external
crates are not part of any inner-layer public signature.

## Deterministic integration tests

Infrastructure integration tests live under `crates/infrastructure/tests/` and are registered as
the `infrastructure` test target. They use a loopback TCP fixture server rather than Reddit's live
network or credentials. The fixture captures the request path and `User-Agent`, sends a
deterministic JSON or error body, and joins its server thread before assertions complete.

The adapter scenarios cover:

- successful listing mapping, including post fields and the returned cursor;
- query parameters, user-agent forwarding, base-path preservation, and reserved-character
  encoding;
- rejection of `.` and `..` before a request, while allowing a dotted name such as `rust.foo`;
- invalid base-URL conversion;
- conversion of an HTTP 503 response;
- malformed listing JSON; and
- domain mapping rejection for invalid post data.

The `ApplicationContainer` scenario obtains a `Box<dyn ListPostsPort>`, executes a real application
request against the local fixture, and verifies the resulting response plus request path and
user-agent. This checks the composition seam without exposing infrastructure types to the caller.

## Official Reddit API reference

The endpoint and listing parameters are based on Reddit's official API documentation:
[Reddit API documentation](https://www.reddit.com/dev/api/). The adapter uses the documented
`GET /r/{subreddit}/new` listing operation with its JSON representation; this initial infrastructure
slice is read-only and does not add OAuth credentials, account scopes, or workflow permissions.
