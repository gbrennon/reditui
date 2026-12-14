# Application layer

Navigation: [user guide](../../README.md) · [domain](domain.md) · [infrastructure](infrastructure.md) ·
[presentation](presentation.md)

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

Application integration tests live under `crates/application/tests/`. The entrypoint loads
`tests/mod.rs`; scenarios are under `tests/scenarios/`, with shared fakes under
`tests/common/fakes/`.

The service tests cover response mapping, exact command forwarding, invalid subreddit and limit
rejection before the outbound call, and outbound-error mapping. Each scenario fake implements
`RedditPostsPort` in its own file and records commands or returns the configured result, keeping
the orchestration and error mapping deterministic.

## Dependency direction

`reditui-application` declares exactly one dependency: the workspace `reditui-domain` crate.
It imports domain types and the Rust standard library only. It has no HTTP, JSON, Ratatui, Clap,
filesystem, or runtime dependency.

```text
infrastructure adapter -> application ports/service -> domain
presentation caller    -> application inbound port
```

Infrastructure implements outbound ports; presentation calls inbound ports. The application layer
must keep infrastructure concerns behind contracts and must not make domain depend on it.

## Continue reading

[User guide](../../README.md) · [domain](domain.md) · [infrastructure](infrastructure.md) ·
[presentation](presentation.md)
