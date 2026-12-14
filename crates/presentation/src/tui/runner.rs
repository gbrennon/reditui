use std::{
    io::{self, Write},
    time::Duration,
};

use crossterm::{
    event::{self, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend, widgets::Paragraph};
use reditui_application::{ListPostsError, ListPostsRequest};

use crate::{
    PresentationError,
    handler::ListPostsHandler,
    tui::{posts_view::PostsView, widgets::loading_indicator::LoadingIndicator},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NavigationCommand {
    Quit,
    Reload(ListPostsRequest),
}

pub fn navigation_command(
    key: KeyCode,
    request: &ListPostsRequest,
    response: &reditui_application::ListPostsResponse,
) -> Option<NavigationCommand> {
    match key {
        KeyCode::Char('q') | KeyCode::Esc => Some(NavigationCommand::Quit),
        KeyCode::Char('r') => Some(NavigationCommand::Reload(ListPostsRequest::new(
            request.subreddit().to_owned(),
            request.limit(),
            None,
        ))),
        KeyCode::Char('n') | KeyCode::PageDown => response.after().map(|after| {
            NavigationCommand::Reload(ListPostsRequest::new(
                request.subreddit().to_owned(),
                request.limit(),
                Some(after.to_owned()),
            ))
        }),
        _ => None,
    }
}

pub struct TuiRunner;

impl Default for TuiRunner {
    fn default() -> Self {
        Self
    }
}

impl TuiRunner {
    pub fn new() -> Self {
        Self
    }

    pub fn run(
        &self,
        subreddit: &str,
        request: ListPostsRequest,
        handler: &ListPostsHandler,
    ) -> Result<(), PresentationError> {
        let mut terminal = Self::enter_terminal()?;
        let result = self.run_session(&mut terminal, subreddit, request, handler);
        let restore_result = Self::leave_terminal(&mut terminal);

        match (result, restore_result) {
            (Err(error), Err(restore_error)) => Err(Self::combine_errors(
                error,
                restore_error,
                "terminal cleanup failed",
            )),
            (Err(error), Ok(())) => Err(error),
            (Ok(()), Err(error)) => Err(error),
            (Ok(()), Ok(())) => Ok(()),
        }
    }

    fn enter_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>, PresentationError> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        if let Err(error) = execute!(&mut stdout, EnterAlternateScreen) {
            return Err(Self::rollback_terminal_setup(error, &mut stdout));
        }

        match Terminal::new(CrosstermBackend::new(stdout)) {
            Ok(terminal) => Ok(terminal),
            Err(error) => {
                let mut stdout = io::stdout();
                Err(Self::rollback_terminal_setup(error, &mut stdout))
            }
        }
    }

    fn rollback_terminal_setup(
        initialization_error: io::Error,
        stdout: &mut io::Stdout,
    ) -> PresentationError {
        let mut error = PresentationError::from(initialization_error);
        Self::append_cleanup_error(&mut error, "disabling raw mode", disable_raw_mode());
        Self::append_cleanup_error(
            &mut error,
            "leaving alternate screen",
            execute!(&mut *stdout, LeaveAlternateScreen),
        );
        error
    }

    fn append_cleanup_error(
        error: &mut PresentationError,
        operation: &str,
        result: io::Result<()>,
    ) {
        if let Err(cleanup_error) = result {
            let message = format!("{}; {operation} failed: {cleanup_error}", error.message());
            *error = PresentationError::new(message);
        }
    }

    fn leave_terminal(
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    ) -> Result<(), PresentationError> {
        let mut first_error = None;

        if let Err(error) = disable_raw_mode() {
            first_error = Some(PresentationError::from(error));
        }
        if let Err(error) = execute!(terminal.backend_mut(), LeaveAlternateScreen)
            && first_error.is_none()
        {
            first_error = Some(PresentationError::from(error));
        }
        if let Err(error) = terminal.show_cursor()
            && first_error.is_none()
        {
            first_error = Some(PresentationError::from(error));
        }

        match first_error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn run_session(
        &self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        subreddit: &str,
        mut request: ListPostsRequest,
        handler: &ListPostsHandler,
    ) -> Result<(), PresentationError> {
        loop {
            match Self::run_page(terminal, subreddit, &request, handler)? {
                NavigationCommand::Quit => return Ok(()),
                NavigationCommand::Reload(next_request) => request = next_request,
            }
        }
    }

    fn run_page(
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        subreddit: &str,
        request: &ListPostsRequest,
        handler: &ListPostsHandler,
    ) -> Result<NavigationCommand, PresentationError> {
        let mut loading = LoadingIndicator::new("Fetching posts");
        terminal
            .draw(|frame| loading.render(frame, frame.area()))
            .map_err(PresentationError::from)?;
        loading.tick();

        match handler.handle(request.clone()) {
            Ok(response) => {
                let view = PostsView::new(subreddit, &response);
                terminal
                    .draw(|frame| view.render(frame, frame.area()))
                    .map_err(PresentationError::from)?;
                Self::wait_for_navigation(request, &response)
            }
            Err(error) => Self::handle_page_error(terminal, error),
        }
    }

    fn handle_page_error(
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        error: ListPostsError,
    ) -> Result<NavigationCommand, PresentationError> {
        Self::render_error(terminal, &error)?;
        match Self::wait_for_exit() {
            Ok(()) => Err(error.into()),
            Err(wait_error) => Err(Self::combine_errors(
                error.into(),
                wait_error,
                "waiting for exit failed",
            )),
        }
    }

    fn wait_for_navigation(
        request: &ListPostsRequest,
        response: &reditui_application::ListPostsResponse,
    ) -> Result<NavigationCommand, PresentationError> {
        loop {
            if event::poll(Duration::from_millis(100))?
                && let Some(key_event) = event::read()?.as_key_press_event()
                && let Some(command) = navigation_command(key_event.code, request, response)
            {
                return Ok(command);
            }
        }
    }

    fn wait_for_exit() -> Result<(), PresentationError> {
        loop {
            if event::poll(Duration::from_millis(100))?
                && let Some(key_event) = event::read()?.as_key_press_event()
                && matches!(key_event.code, KeyCode::Char('q') | KeyCode::Esc)
            {
                return Ok(());
            }
        }
    }

    fn combine_errors(
        primary: PresentationError,
        secondary: PresentationError,
        context: &str,
    ) -> PresentationError {
        PresentationError::new(format!("{primary}; {context}: {secondary}"))
    }

    fn render_error(
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        error: &ListPostsError,
    ) -> Result<(), PresentationError> {
        let message = format!("Error: {error}");
        terminal
            .draw(|frame| frame.render_widget(Paragraph::new(message), frame.area()))
            .map_err(PresentationError::from)?;
        terminal
            .backend_mut()
            .flush()
            .map_err(PresentationError::from)
    }
}
