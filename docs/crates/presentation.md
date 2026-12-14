# Presentation layer

Navigation: [user guide](../../README.md) · [domain](domain.md) · [application](application.md) ·
[infrastructure](infrastructure.md)

`reditui-presentation` composes the application inbound contract with the terminal UI. HTTP,
Reddit wire formats, and adapter construction stay outside handlers and rendering code.

## Composition root

`CompositionRoot::compose` is the only presentation construction path:

1. The root CLI creates `RedditApiConfig` and `ApplicationContainer`.
2. The container builds `RedditPostsAdapter` and injects it into `ListPostsService`.
3. The container returns `Box<dyn ListPostsPort>`.
4. `CompositionRoot` injects that port into `ListPostsHandler` and creates the application.
5. `PresentationApplication::run` maps CLI values to `ListPostsRequest` and starts `TuiRunner`.

```text
root CLI -> CompositionRoot -> ApplicationContainer
                         -> ListPostsHandler -> application ListPostsPort
                         -> TuiRunner
```

The infrastructure container is used only at this composition seam. Handler behavior is expressed
through application contracts.

## Handler boundary

`ListPostsHandler` owns one private `Box<dyn ListPostsPort>`. `handle` accepts a
`ListPostsRequest` and returns the inbound port's `ListPostsResponse` or `ListPostsError`.

The handler does not construct services, perform HTTP, decode JSON, or know Reddit adapters.
`PresentationError` wraps application and terminal errors without exposing infrastructure types.

## TUI and terminal lifecycle

The `tui` module owns Ratatui rendering and Crossterm lifecycle work:

- `PostsView` renders the subreddit, post title, author, and score.
- `TuiRunner` enters raw mode and the alternate screen, draws loading, then calls the handler.
- Successful responses render through `PostsView`; errors render an error paragraph and return.
- The session stays open until `q` or `Esc` is pressed.
- Every exit path disables raw mode, leaves the alternate screen, and restores the cursor.
- Setup and cleanup failures become `PresentationError`; cleanup errors are combined with a primary
  error when both occur.

## Loading indicator

`LoadingIndicator` wraps `throbber-widgets-tui` with a private `Throbber` and `ThrobberState`.
`new` selects `BRAILLE_SIX` and `WhichUse::Spin`, `tick` calls `calc_next`, and `render` uses
Ratatui's stateful-widget API.

Rendering returns safely for empty areas and uses saturating arithmetic to center the line in a
small terminal. The wrapper does not perform application work or terminal I/O.

## CLI usage

The root package owns Clap parsing only. It accepts a positional subreddit and `--limit`/`-l`
(default 25), then builds configuration and composition. It does not render Ratatui widgets.

```bash
cargo run -- --help
cargo run -- rust
cargo run -- rust --limit 10
```

The help command exits before starting the TUI. The current CLI performs one newest-post request;
authentication, comments, voting, saving, search, and interactive pagination are not implemented.

## Tests

Presentation integration tests live under `crates/presentation/tests/`, with shared fakes and
scenario modules outside production source. Handler tests verify request forwarding and error
propagation with injected `ListPostsPort` fakes.

Ratatui `TestBackend` tests verify subreddit/post labels, a Braille spinner, tick advancement, and
safe rendering into an empty area. Tests avoid Reddit credentials, live network calls, and terminal
side effects.

## Continue reading

See the [user guide](../../README.md) for prerequisites, troubleshooting, and development checks.
