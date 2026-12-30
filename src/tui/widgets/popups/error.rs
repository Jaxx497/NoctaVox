use crate::{
    theme::DisplayTheme,
    tui::widgets::popup::{FRAME_X, popup_frame},
    ui_state::UiState,
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Stylize},
    widgets::{Paragraph, StatefulWidget, Widget, Wrap},
};
use unicode_width::UnicodeWidthStr;

const MIN_WIDTH: u16 = 30;
const MAX_WIDTH: u16 = 60;

pub struct ErrorMsg;
impl StatefulWidget for ErrorMsg {
    type State = UiState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let theme = state.theme.get_display_theme(true);
        let message = state.get_error().unwrap_or("No error to display");
        let text = Paragraph::new(message)
            .wrap(Wrap { trim: false })
            .centered();

        let longest = message.lines().map(|l| l.width()).max().unwrap_or(0) as u16;
        let width = longest
            .clamp(MIN_WIDTH, MAX_WIDTH)
            .min(area.width.saturating_sub(FRAME_X * 2 + 2));
        let height = wrapped_height(&text, width);

        let theme = DisplayTheme {
            bg: theme.bg_error,
            border: Color::White,
            accent: Color::White,
            text_muted_lit: Color::White,
            ..theme.clone()
        };
        let hints = [("esc", "close")];
        let inner = popup_frame(area, buf, &theme, "Error", &hints, (width, height));
        text.fg(Color::White).render(inner, buf);
    }
}

fn wrapped_height(text: &Paragraph, width: u16) -> u16 {
    let mut page = Buffer::empty(Rect::new(0, 0, width, 30));
    text.render(page.area, &mut page);
    let used = |y: &u16| (0..width).any(|x| page[(x, *y)].symbol() != " ");
    (0..page.area.height).rev().find(used).unwrap_or(0) + 1
}
