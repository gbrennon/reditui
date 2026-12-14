# Domain layer

Navigation: [user guide](../../README.md) · [application](application.md) ·
[infrastructure](infrastructure.md) · [presentation](presentation.md)

The `reditui-domain` crate models Reddit post listings without infrastructure concerns.
Its module taxonomy is organized around aggregates, entities, value objects, errors, and messages.

## Taxonomy

- **Aggregate:** `SubredditFeed` is the aggregate root. It owns a `SubredditName`, the current
  `Vec<Post>`, and an optional `ListingCursor`.
- **Entity:** `Post` combines a `PostId`, `PostTitle`, author, `PostScore`, and URL. Its fields are
  private and exposed through read-only accessors.
- **Value objects:** `SubredditName`, `PostId`, `PostTitle`, and `ListingCursor` reject empty or
  whitespace-only values and expose their contents through `as_str`. `PostScore` represents a
  signed `i64` score and exposes it through `value`.
- **Error:** `DomainValidationError` reports validation failures using domain-owned messages.
- **Messages:** `ListNewPostsCommand` requests a listing, while `SubredditPostsListed` records a
  completed listing result.

The crate root re-exports these domain types; implementation definitions remain in their
corresponding module areas.

## `SubredditFeed` behavior

`SubredditFeed::new` creates a feed for a subreddit with no posts and no cursor.
`record_listing(posts, after)` records one listing by replacing the existing posts and cursor
together. It does not append to the existing listing. The aggregate provides read-only accessors
for the subreddit, posts, and optional cursor.

## Commands and events

`ListNewPostsCommand` represents the intention to request newer posts. It contains a
`SubredditName`, a limit from 1 through 100, and an optional `ListingCursor`; invalid limits
return `DomainValidationError`.

`SubredditPostsListed` represents the fact that a listing occurred. It carries the resulting
`SubredditFeed` and exposes that feed through a read-only accessor.

## Tests

Domain tests are inline: each implementation file ends with its `#[cfg(test)] mod tests` block.
The domain crate does not use a separate `crates/domain/tests/` integration-test directory.

## Dependency rule

The domain layer is dependency-free. Its package manifest has no dependencies, and its source
imports only domain modules and the Rust standard library. Domain code must not import outward
layers such as application, infrastructure, or presentation; those layers depend on domain, not the
reverse.

## Continue reading

- [Application layer](application.md): turns user requests into domain commands.
- [Infrastructure layer](infrastructure.md): fetches Reddit data through adapters.
- [Presentation layer](presentation.md): connects the CLI and TUI to the application.
- [User guide](../../README.md): install and run `reditui`.
