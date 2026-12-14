use ratatui::{Frame, layout::Rect, text::Span};
use throbber_widgets_tui::{BRAILLE_SIX, Throbber, ThrobberState, WhichUse};

pub struct LoadingIndicator<'a> {
    throbber: Throbber<'a>,
    state: ThrobberState,
}

impl<'a> LoadingIndicator<'a> {
    pub fn new(label: impl Into<Span<'a>>) -> Self {
        Self {
            throbber: Throbber::default()
                .label(label.into())
                .throbber_set(BRAILLE_SIX)
                .use_type(WhichUse::Spin),
            state: ThrobberState::default(),
        }
    }

    pub fn tick(&mut self) {
        self.state.calc_next();
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect) {
        if area.width == 0 || area.height == 0 {
            return;
        }

        let width = self.throbber.to_line(&self.state).width() as u16;
        let x = area.x.saturating_add(area.width.saturating_sub(width) / 2);
        let y = area.y.saturating_add(area.height.saturating_sub(1) / 2);
        let line_area = Rect::new(x, y, width.min(area.width).max(1), 1);
        frame.render_stateful_widget(self.throbber.clone(), line_area, &mut self.state);
    }
}
