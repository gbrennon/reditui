# Application layer

The `reditui-application` crate coordinates the listing use case through ports. It owns
application requests, responses, and error contracts while depending on the domain model for
commands, events, and validation.

## Ports

`ListPostsPort` is the inbound application contract. It exposes one operation:

```rust
fn execute(
    &self,
    request: ListPostsRequest,
) -> Result<ListPostsResponse, ListPostsError>
```

Callers provide an application request and receive either response DTOs or an application-owned
error. The port does not expose HTTP clients, wire formats, or infrastructure error types.

`RedditPostsPort` is the outbound contract used by the application service. Its operation accepts
the domain `ListNewPostsCommand` and returns the domain `SubredditPostsListed` event or an
application-owned `RedditPostsPortError`:

```rust
fn list_new_posts(
    &self,
    command: ListNewPostsCommand,
) -> Result<SubredditPostsListed, RedditPostsPortError>
```

An infrastructure adapter implements this port; the application layer depends only on the
contract.

## DTO-only boundary

The application DTOs are private-field data carriers with constructors and read-only accessors:

- `ListPostsRequest` contains a `String` subreddit, a `u16` limit, and an optional `String`
  `after` cursor.
- `PostResponse` contains primitive `String` fields for the post ID, title, author, and URL,
  plus an `i64` score.
- `ListPostsResponse` contains a `Vec<PostResponse>` and an optional `String` `after` cursor.

DTO constructors do not validate or orchestrate the use case. Domain validation occurs when the
service maps a request into domain value objects and a domain command. DTOs keep the inbound and
outbound application boundary independent of HTTP, JSON, Ratatui, Clap, filesystem, and runtime
specific types.

## `ListPostsService` orchestration

`ListPostsService` owns one dependency: an injected `Box<dyn RedditPostsPort>`. Its `new`
constructor receives that outbound port, and its `ListPostsPort::execute` implementation follows
this sequence:

1. Convert the request subreddit into a domain `SubredditName`.
2. Convert an optional request cursor into a domain `ListingCursor`.
3. Construct `ListNewPostsCommand` with the subreddit, limit, and optional cursor. The domain
   command enforces a limit from 1 through 100.
4. Call `RedditPostsPort::list_new_posts` with the command.
5. Map the returned `SubredditPostsListed` event and its `SubredditFeed` into
   `ListPostsResponse` and `PostResponse` values, including the resulting cursor.

Invalid subreddit, cursor, or limit validation is mapped to `ListPostsError` as an invalid
request, and the outbound port is not called. A `RedditPostsPortError` is converted to
`ListPostsError` as an outbound failure while preserving its message. The service does not
construct another application service and does not import infrastructure modules.

## Integration tests and fakes

Application integration tests live under `crates/application/tests/`, not in production source.
The `tests/application.rs` entrypoint loads `tests/mod.rs`; scenarios are grouped under
`tests/scenarios/`, and shared test doubles are under `tests/common/fakes/`.

`list_posts_service.rs` covers these behaviors:

- mapping a domain listing event into response DTOs;
- forwarding subreddit, limit, and cursor values to the outbound command;
- rejecting an invalid subreddit before calling the outbound port;
- rejecting a limit above 100 before calling the outbound port;
- rejecting a zero limit before calling the outbound port; and
- mapping an outbound failure into `ListPostsError`.

Each scenario-specific fake implements `RedditPostsPort` in its own file. The success and
forwarding fakes record received commands and return a configured event; the outbound-error fake
records the command and returns a configured `RedditPostsPortError`. This keeps service tests
deterministic while exercising the real application orchestration and error mapping.

## Dependency direction

`reditui-application` declares exactly one dependency: the workspace `reditui-domain` crate.
Its production source imports domain types and the Rust standard library; it has no HTTP, JSON,
Ratatui, Clap, filesystem, or runtime dependency. Outer adapters provide implementations of the
outbound port, while callers use the inbound port, so dependencies point inward:

```text
infrastructure adapter -> application ports/service -> domain
presentation caller    -> application inbound port
```

The application layer must keep infrastructure concerns behind its port contracts and must not
make domain or presentation depend on application implementation details.
