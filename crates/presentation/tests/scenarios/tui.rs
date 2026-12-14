use ratatui::{Terminal, backend::TestBackend, layout::Rect};
use reditui_application::{ListPostsResponse, PostResponse};
use reditui_presentation::tui::{
    posts_view::PostsView, widgets::loading_indicator::LoadingIndicator,
};

fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect()
}

fn render_indicator(indicator: &mut LoadingIndicator<'_>) -> String {
    let mut terminal = Terminal::new(TestBackend::new(40, 8)).expect("test terminal");
    terminal
        .draw(|frame| indicator.render(frame, frame.area()))
        .expect("indicator renders");
    buffer_text(&terminal)
}

fn braille_symbol(text: &str) -> char {
    text.chars()
        .find(|character| matches!(*character as u32, 0x2800..=0x28ff))
        .expect("a braille spinner symbol")
}

#[test]
fn renders_the_loading_label() {
    let mut indicator = LoadingIndicator::new("Fetching posts");

    let rendered = render_indicator(&mut indicator);

    assert!(rendered.contains("Fetching posts"));
}

#[test]
fn renders_a_braille_spinner_symbol() {
    let mut indicator = LoadingIndicator::new("Fetching posts");

    let rendered = render_indicator(&mut indicator);

    assert!(matches!(braille_symbol(&rendered) as u32, 0x2800..=0x28ff));
}

#[test]
fn tick_advances_the_spinner_symbol() {
    let mut indicator = LoadingIndicator::new("Fetching posts");
    let before = braille_symbol(&render_indicator(&mut indicator));

    indicator.tick();
    let after = braille_symbol(&render_indicator(&mut indicator));

    assert_ne!(before, after);
}

#[test]
fn renders_safely_into_an_empty_area() {
    let mut terminal = Terminal::new(TestBackend::new(4, 2)).expect("test terminal");
    let mut indicator = LoadingIndicator::new("x");

    terminal
        .draw(|frame| indicator.render(frame, Rect::new(0, 0, 0, 0)))
        .expect("empty area is safe");
}

#[test]
fn renders_subreddit_and_post_rows() {
    let response = ListPostsResponse::new(
        vec![PostResponse::new(
            "abc123".to_owned(),
            "A title".to_owned(),
            "author".to_owned(),
            42,
            "https://example.test/posts/abc123".to_owned(),
        )],
        None,
    );
    let view = PostsView::new("rust", &response);
    let mut terminal = Terminal::new(TestBackend::new(60, 8)).expect("test terminal");

    terminal
        .draw(|frame| view.render(frame, frame.area()))
        .expect("posts view renders");
    let rendered = buffer_text(&terminal);

    assert!(rendered.contains("r/rust"));
    assert!(rendered.contains("A title"));
    assert!(rendered.contains("author"));
}
#[test]
fn refresh_navigation_clears_the_cursor() {
    let request = reditui_application::ListPostsRequest::new(
        "rust".to_owned(),
        25,
        Some("t3_previous".to_owned()),
    );
    let response = ListPostsResponse::new(Vec::new(), Some("t3_next".to_owned()));

    let command = reditui_presentation::tui::runner::navigation_command(
        crossterm::event::KeyCode::Char('r'),
        &request,
        &response,
    );

    assert_eq!(
        command,
        Some(
            reditui_presentation::tui::runner::NavigationCommand::Reload(
                reditui_application::ListPostsRequest::new("rust".to_owned(), 25, None),
            )
        )
    );
}

#[test]
fn next_page_navigation_forwards_the_response_cursor() {
    let request = reditui_application::ListPostsRequest::new("rust".to_owned(), 25, None);
    let response = ListPostsResponse::new(Vec::new(), Some("t3_next".to_owned()));

    let command = reditui_presentation::tui::runner::navigation_command(
        crossterm::event::KeyCode::Char('n'),
        &request,
        &response,
    );

    assert_eq!(
        command,
        Some(
            reditui_presentation::tui::runner::NavigationCommand::Reload(
                reditui_application::ListPostsRequest::new(
                    "rust".to_owned(),
                    25,
                    Some("t3_next".to_owned()),
                ),
            )
        )
    );
}
#[test]
fn next_page_navigation_is_ignored_without_a_cursor() {
    let request = reditui_application::ListPostsRequest::new("rust".to_owned(), 25, None);
    let response = ListPostsResponse::new(Vec::new(), None);

    let command = reditui_presentation::tui::runner::navigation_command(
        crossterm::event::KeyCode::PageDown,
        &request,
        &response,
    );

    assert_eq!(command, None);
}
