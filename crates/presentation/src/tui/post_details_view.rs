use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, Borders, Paragraph, Wrap},
};
use reditui_application::PostDetailsResponse;

pub struct PostDetailsView<'a> {
    response: &'a PostDetailsResponse,
    scroll: usize,
}

impl<'a> PostDetailsView<'a> {
    pub fn new(response: &'a PostDetailsResponse, scroll: usize) -> Self {
        Self { response, scroll }
    }

    pub fn max_scroll(&self) -> usize {
        self.content().lines().count().saturating_sub(1)
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let scroll = u16::try_from(self.scroll).unwrap_or(u16::MAX);
        let paragraph = Paragraph::new(self.content())
            .block(Block::default().borders(Borders::ALL).title("Post details"))
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0));
        frame.render_widget(paragraph, area);
    }

    fn content(&self) -> String {
        let post = self.response.post();
        let body = if self.response.body().is_empty() {
            format!("Link: {}", post.url())
        } else {
            self.response.body().to_owned()
        };
        let mut content = format!(
            "{}\nby u/{} | {} points\n\n{}\n\nComments",
            post.title(),
            post.author(),
            post.score(),
            body,
        );
        for comment in self.response.comments() {
            content.push_str(&format!(
                "\n\nu/{} | {} points\n{}",
                comment.author(),
                comment.score(),
                comment.body(),
            ));
        }
        content
    }
}
