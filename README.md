# reditui

`reditui` is a terminal Reddit reader for browsing a subreddit’s newest posts.

## Status

The current slice lists newest posts in a terminal UI with refresh, cursor pagination, and
read-only post details with top-level comments. OAuth login is available for the same
invocation. Voting, saving, search, replies, and notifications are not implemented yet.
Reddit may reject anonymous requests with `403 Forbidden`.

## Requirements

- Rust stable with `cargo` and `rustup`.
- Network access to Reddit for live requests.
- A Reddit installed-app client ID for authenticated browsing.
- The redirect URI `http://127.0.0.1:8765/callback` registered in the Reddit app.

## Run the application

Show command help:

```bash
cargo run -- --help
```

Browse a subreddit with the default limit of 25 posts:

```bash
cargo run -- rust
```

Choose a limit from 1 through 100:

```bash
cargo run -- rust --limit 10
```

Authenticate with Reddit before fetching posts:

```bash
cargo run -- rust --login --client-id YOUR_INSTALLED_APP_CLIENT_ID
```

The command prints the OAuth URL. Open it in a browser, approve the requested `identity read`
scopes, and return to the terminal. The callback listener accepts only localhost HTTP redirects.
Authentication and browsing happen in the same process; the session is not persisted yet, so
repeat `--login` for a later invocation.

The CLI uses `https://www.reddit.com` for authorization, `https://oauth.reddit.com` for
authenticated API requests, and the user-agent `reditui/0.1.0`.
While browsing, press `Up`/`Down` or `j`/`k` to select a post, `Enter` to open its read-only
details and top-level comments, `Esc` to return to the feed, `r` to refresh from the first
page, `n` or `PageDown` to fetch the next page, and `q` to quit.

## Troubleshooting

If Reddit returns `403 Forbidden`, authenticate with `--login` and an installed-app client ID.
The application reports HTTP errors instead of panicking. Successful OAuth mapping, bearer
requests, post mapping, and rendering are covered by captured HTTP fixtures and deterministic
TUI tests; live Reddit success still depends on Reddit access policy and credentials.

## Documentation map

- [Domain layer](docs/crates/domain.md): aggregates, entities, and value objects.
- [Application layer](docs/crates/application.md): ports, DTOs, and orchestration.
- [Infrastructure layer](docs/crates/infrastructure.md): Reddit HTTP adapter and fixtures.
- [Presentation layer](docs/crates/presentation.md): composition, handler, and TUI boundaries.

## Development checks

```bash
scripts/check_format.sh
scripts/run_tests.sh
scripts/check_lint.sh
scripts/build.sh
scripts/check_workflows.sh
```

Documentation changes in this maintenance series keep each Markdown file below 100 lines.
