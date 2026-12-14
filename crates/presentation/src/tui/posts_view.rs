use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    widgets::{Block, Borders, List, ListItem},
};
use reditui_application::ListPostsResponse;

pub struct PostsView<'a> {
    subreddit: &'a str,
    response: &'a ListPostsResponse,
    selected_index: usize,
}

impl<'a> PostsView<'a> {
    pub fn new(subreddit: &'a str, response: &'a ListPostsResponse) -> Self {
        Self::with_selection(subreddit, response, 0)
    }

    pub fn with_selection(
        subreddit: &'a str,
        response: &'a ListPostsResponse,
        selected_index: usize,
    ) -> Self {
        Self {
            subreddit,
            response,
            selected_index,
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let rows = self
            .response
            .posts()
            .iter()
            .enumerate()
            .map(|(index, post)| {
                let item = ListItem::new(vec![
                    post.title().to_owned().into(),
                    format!("u/{} | {} points", post.author(), post.score()).into(),
                ]);
                if index == self.selected_index {
                    item.style(Style::default().add_modifier(Modifier::REVERSED))
                } else {
                    item
                }
            })
            .collect::<Vec<_>>();
        let list = List::new(rows).block(Block::default().borders(Borders::ALL).title(format!(
            "r/{} | r: refresh | n/PageDown: next page | q/Esc: quit",
            self.subreddit
        )));
        frame.render_widget(list, area);
    }
}
