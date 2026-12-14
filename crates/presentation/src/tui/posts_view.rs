use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, Borders, List, ListItem},
};
use reditui_application::ListPostsResponse;

pub struct PostsView<'a> {
    subreddit: &'a str,
    response: &'a ListPostsResponse,
}

impl<'a> PostsView<'a> {
    pub fn new(subreddit: &'a str, response: &'a ListPostsResponse) -> Self {
        Self {
            subreddit,
            response,
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let rows = self
            .response
            .posts()
            .iter()
            .map(|post| {
                ListItem::new(vec![
                    post.title().to_owned().into(),
                    format!("u/{} | {} points", post.author(), post.score()).into(),
                ])
            })
            .collect::<Vec<_>>();
        let list = List::new(rows).block(Block::default().borders(Borders::ALL).title(format!(
            "r/{} | r: refresh | n/PageDown: next page | q/Esc: quit",
            self.subreddit
        )));
        frame.render_widget(list, area);
    }
}
