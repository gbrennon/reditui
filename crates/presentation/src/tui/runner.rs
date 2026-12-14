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
use reditui_application::{
    GetPostDetailsRequest, ListPostsError, ListPostsRequest, ListPostsResponse,
    PostDetailsResponse, PostResponse,
};

use crate::{
    PresentationError,
    handler::{GetPostDetailsHandler, ListPostsHandler},
    tui::{
        post_details_view::PostDetailsView, posts_view::PostsView,
        widgets::loading_indicator::LoadingIndicator,
    },
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NavigationCommand {
    Quit,
    Reload(ListPostsRequest),
    MoveSelection(usize),
    OpenDetails(PostResponse),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DetailNavigation {
    Back,
    Quit,
    Scroll(usize),
}

pub fn navigation_command(
    key: KeyCode,
    request: &ListPostsRequest,
    response: &ListPostsResponse,
    selected_index: usize,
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
        KeyCode::Up | KeyCode::Char('k') => Some(NavigationCommand::MoveSelection(
            selected_index.saturating_sub(1),
        )),
        KeyCode::Down | KeyCode::Char('j') => Some(NavigationCommand::MoveSelection(
            selected_index
                .saturating_add(1)
                .min(response.posts().len().saturating_sub(1)),
        )),
        KeyCode::Enter => response
            .posts()
            .get(selected_index)
            .cloned()
            .map(NavigationCommand::OpenDetails),
        _ => None,
    }
}

pub fn detail_navigation_command(
    key: KeyCode,
    scroll: usize,
    max_scroll: usize,
) -> Option<DetailNavigation> {
    match key {
        KeyCode::Esc => Some(DetailNavigation::Back),
        KeyCode::Char('q') => Some(DetailNavigation::Quit),
        KeyCode::Up | KeyCode::Char('k') => {
            Some(DetailNavigation::Scroll(scroll.saturating_sub(1)))
        }
        KeyCode::Down | KeyCode::Char('j') => Some(DetailNavigation::Scroll(
            scroll.saturating_add(1).min(max_scroll),
        )),
        _ => None,
    }
}

fn details_request(subreddit: &str, post: &PostResponse) -> GetPostDetailsRequest {
    GetPostDetailsRequest::new(subreddit.to_owned(), post.id().to_owned())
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
        details_handler: &GetPostDetailsHandler,
    ) -> Result<(), PresentationError> {
        let mut terminal = Self::enter_terminal()?;
        let result = self.run_session(&mut terminal, subreddit, request, handler, details_handler);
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
        details_handler: &GetPostDetailsHandler,
    ) -> Result<(), PresentationError> {
        let mut selected_index = 0;
        loop {
            match Self::run_page(terminal, subreddit, &request, selected_index, handler)? {
                NavigationCommand::Quit => return Ok(()),
                NavigationCommand::Reload(next_request) => {
                    request = next_request;
                    selected_index = 0;
                }
                NavigationCommand::MoveSelection(next_index) => selected_index = next_index,
                NavigationCommand::OpenDetails(post) => {
                    match Self::run_details(terminal, subreddit, &post, details_handler)? {
                        DetailNavigation::Back => {}
                        DetailNavigation::Quit => return Ok(()),
                        DetailNavigation::Scroll(_) => unreachable!(),
                    }
                }
            }
        }
    }

    fn run_page(
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        subreddit: &str,
        request: &ListPostsRequest,
        selected_index: usize,
        handler: &ListPostsHandler,
    ) -> Result<NavigationCommand, PresentationError> {
        let mut loading = LoadingIndicator::new("Fetching posts");
        terminal
            .draw(|frame| loading.render(frame, frame.area()))
            .map_err(PresentationError::from)?;
        loading.tick();

        match handler.handle(request.clone()) {
            Ok(response) => {
                let view = PostsView::with_selection(subreddit, &response, selected_index);
                terminal
                    .draw(|frame| view.render(frame, frame.area()))
                    .map_err(PresentationError::from)?;
                Self::wait_for_navigation(request, &response, selected_index)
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

    fn run_details(
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        subreddit: &str,
        post: &PostResponse,
        handler: &GetPostDetailsHandler,
    ) -> Result<DetailNavigation, PresentationError> {
        let request = details_request(subreddit, post);
        match handler.handle(request) {
            Ok(response) => Self::run_detail_view(terminal, &response),
            Err(error) => Self::handle_detail_error(terminal, error),
        }
    }

    fn run_detail_view(
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        response: &PostDetailsResponse,
    ) -> Result<DetailNavigation, PresentationError> {
        let mut scroll = 0;
        loop {
            let view = PostDetailsView::new(response, scroll);
            terminal
                .draw(|frame| view.render(frame, frame.area()))
                .map_err(PresentationError::from)?;

            match Self::wait_for_detail_navigation(scroll, view.max_scroll())? {
                DetailNavigation::Scroll(next_scroll) => scroll = next_scroll,
                navigation => return Ok(navigation),
            }
        }
    }

    fn handle_detail_error(
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        error: ListPostsError,
    ) -> Result<DetailNavigation, PresentationError> {
        Self::render_error(terminal, &error)?;
        let presentation_error: PresentationError = error.into();
        loop {
            if let Some(navigation) = Self::read_detail_error_navigation()? {
                return Self::finish_detail_error(navigation, &presentation_error);
            }
        }
    }

    fn finish_detail_error(
        navigation: DetailNavigation,
        error: &PresentationError,
    ) -> Result<DetailNavigation, PresentationError> {
        match navigation {
            DetailNavigation::Back => Ok(DetailNavigation::Back),
            DetailNavigation::Quit => Err(error.clone()),
            DetailNavigation::Scroll(_) => unreachable!(),
        }
    }

    fn read_detail_error_navigation() -> Result<Option<DetailNavigation>, PresentationError> {
        if !event::poll(Duration::from_millis(100))? {
            return Ok(None);
        }
        let Some(key_event) = event::read()?.as_key_press_event() else {
            return Ok(None);
        };

        Ok(match key_event.code {
            KeyCode::Esc => Some(DetailNavigation::Back),
            KeyCode::Char('q') => Some(DetailNavigation::Quit),
            _ => None,
        })
    }

    fn wait_for_detail_navigation(
        scroll: usize,
        max_scroll: usize,
    ) -> Result<DetailNavigation, PresentationError> {
        loop {
            if event::poll(Duration::from_millis(100))?
                && let Some(key_event) = event::read()?.as_key_press_event()
                && let Some(navigation) =
                    detail_navigation_command(key_event.code, scroll, max_scroll)
            {
                return Ok(navigation);
            }
        }
    }

    fn wait_for_navigation(
        request: &ListPostsRequest,
        response: &ListPostsResponse,
        selected_index: usize,
    ) -> Result<NavigationCommand, PresentationError> {
        loop {
            if event::poll(Duration::from_millis(100))?
                && let Some(key_event) = event::read()?.as_key_press_event()
                && let Some(command) =
                    navigation_command(key_event.code, request, response, selected_index)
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
