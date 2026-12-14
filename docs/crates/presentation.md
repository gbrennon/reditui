# Presentation layer

The `reditui-presentation` crate is the outer presentation layer. It composes the
application inbound contract with the terminal user interface (TUI), while keeping
HTTP, Reddit wire formats, and infrastructure construction out of handlers and TUI
rendering code.

## Composition-root wiring

`CompositionRoot::compose` is the presentation construction path from infrastructure
to the running application:

1. The root CLI creates a `RedditApiConfig` and passes it to
   `ApplicationContainer::new`.
2. The container constructs and owns the configured `RedditPostsAdapter`.
3. `ApplicationContainer::list_posts_port` injects that adapter into the application
   `ListPostsService` and returns the service as `Box<dyn ListPostsPort>`.
4. `CompositionRoot::compose` passes that application inbound port to
   `ListPostsHandler::new` and creates a `PresentationApplication` with the handler.
5. `PresentationApplication` owns the handler and a `TuiRunner`; its `run` method
   creates a `ListPostsRequest` and delegates the session to the runner.

The resulting dependency direction is inward at the handler boundary:

```text
root CLI -> CompositionRoot -> ApplicationContainer
                         -> ListPostsHandler -> application ListPostsPort
                         -> TuiRunner
```

The infrastructure adapter remains behind the application ports. The presentation
crate can use the infrastructure container at this single composition seam, but its
application behavior is expressed through application contracts.

## Handler boundary

`ListPostsHandler` has one private dependency: an injected
`Box<dyn ListPostsPort>`. Its `handle` method accepts a `ListPostsRequest` and returns
either a `ListPostsResponse` or `ListPostsError` by directly delegating to that
inbound port.

The handler does not construct services, perform HTTP requests, decode JSON, or
know about Reddit adapters. It imports only application request, response, error,
and inbound-port types. This keeps handler tests independent of infrastructure and
makes the application use case replaceable at the presentation boundary.

`PresentationApplication` converts the CLI's subreddit and limit values into the
application request. Presentation errors wrap application and terminal I/O errors
without exposing infrastructure error types.

## TUI boundary and terminal lifecycle

The `tui` module owns Ratatui rendering and Crossterm terminal lifecycle concerns:

- `PostsView` renders the subreddit title and each post's title, author, and score
  from `ListPostsResponse`.
- `TuiRunner` enters raw mode and the alternate screen, creates a Crossterm-backed
  Ratatui terminal, and draws the loading state before calling the handler.
- A successful handler response is rendered by `PostsView`. An application error is
  rendered as an error paragraph and returned after the session ends.
- The runner keeps the session active until it receives `q` or `Esc`, polling for key
  events at a short interval.
- On every exit path, the runner disables raw mode, leaves the alternate screen, and
  shows the cursor. If setup or cleanup fails, those terminal errors are converted to
  `PresentationError`; cleanup failures are combined with the primary error when both
  occur.

The runner keeps the user session open after the initial fetch rather than exiting
immediately after rendering. Terminal restoration is part of the runner's lifecycle
responsibility, so the command returns with the terminal state cleaned up even when
rendering, input polling, or the handler reports an error.

## `LoadingIndicator`

`LoadingIndicator` is a small presentation wrapper around the
`throbber-widgets-tui` widget. It owns a private `Throbber` and `ThrobberState` and
exposes three operations:

- `new` configures the default throbber with the `BRAILLE_SIX` symbol set and
  spinning mode, then applies the supplied label.
- `tick` advances the state with `ThrobberState::calc_next`.
- `render` draws the current state through Ratatui's stateful-widget API.

Before calculating its drawing rectangle, `render` returns for a zero-width or
zero-height area. For non-empty areas it uses saturating arithmetic to center the
line and clamps the width to the available area, so a small terminal cannot cause
coordinate underflow or an invalid draw rectangle. The runner draws the loading
indicator before the handler call and advances it once; the wrapper itself does not
perform application work or terminal I/O.

## Root CLI responsibility and help path

The root `reditui` package owns command-line parsing only. Its `src/main.rs` remains a
thin entry point that calls `CliRunner::run`. The CLI module uses Clap to parse a
positional subreddit and a `--limit`/`-l` value (defaulting to 25), then creates the
Reddit API configuration and infrastructure container before handing composition to
`CompositionRoot`. It does not render Ratatui widgets or manage terminal state.

The root manifest depends on Clap, `reditui-infrastructure`, and
`reditui-presentation`. Ratatui, Crossterm, and the throbber widget are presentation
concerns; HTTP and serialization dependencies stay in infrastructure. The command's
help path is therefore available without starting the TUI:

```text
cargo run -- --help
```

Clap prints the command name and description (`Browse newest Reddit posts`) together
with the positional subreddit argument and limit option, then exits before the
composition or terminal session starts.

## Injected-fake and `TestBackend` tests

Presentation integration tests are registered as the `presentation` target under
`crates/presentation/tests/`. The test entry point loads scenario modules, with
shared fakes under `tests/common/fakes/` and scenario-specific tests under
`tests/scenarios/` rather than in production source.

Handler scenarios inject a fake `ListPostsPort` into `ListPostsHandler`:

- the forwarding fake records the exact `ListPostsRequest` and returns a configured
  response;
- the response scenario verifies that the handler returns the inbound response; and
- the error fake returns a configured `ListPostsError`, verifying error propagation.

TUI scenarios use Ratatui's `TestBackend` instead of a real terminal. They verify
that `PostsView` renders the subreddit and post rows, and that `LoadingIndicator`
renders its label and a Braille spinner symbol, changes symbols after `tick`, and
returns safely when given an empty area. These tests observe rendered buffer content
and exercise injected collaborators without Reddit credentials, live network calls,
or terminal side effects.
