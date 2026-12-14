# reditui

`reditui` is a terminal Reddit reader for browsing a subreddit’s newest posts.

## Status

The current slice performs one read-only newest-post request and renders the result in a
terminal UI. Authentication, comments, voting, saving, search, and interactive pagination
are not implemented yet. Reddit may reject anonymous requests with `403 Forbidden`.

## Requirements

- Rust stable with `cargo` and `rustup`.
- Network access to Reddit for live requests.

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

Quit the TUI with `q` or `Esc`.

The CLI currently uses `https://www.reddit.com` and the user-agent `reditui/0.1.0`.
Those values are configured in the infrastructure composition path, not exposed as CLI flags.

## Troubleshooting

If Reddit returns `403 Forbidden`, the request reached Reddit but anonymous access was
blocked. The application reports the error instead of panicking. Successful mapping and
rendering are covered by captured HTTP fixtures and deterministic TUI tests; live Reddit
success depends on Reddit access policy and credentials.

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
