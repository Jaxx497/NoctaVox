use crate::ui_state::{LayoutStyle, Pane, UiState};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, StatefulWidget, Widget},
};

pub struct SearchBar;

impl StatefulWidget for SearchBar {
    type State = UiState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        if area.is_empty() {
            return;
        }

        let typing = matches!(state.get_pane(), Pane::Search);
        let focus = typing || matches!(state.get_pane(), Pane::TrackList);
        let theme = state.theme.get_display_theme(focus);
        let quiet = state.theme.get_display_theme(false).border;
        let line = if typing { theme.accent } else { quiet };

        let bar = match state.layout {
            LayoutStyle::Minimal => area,
            LayoutStyle::Traditional => {
                Block::new().bg(theme.bg).render(area, buf);
                if theme.has_borders() {
                    let mut set = theme.border_type.to_border_set();
                    (set.bottom_left, set.bottom_right) = match theme.border_type {
                        BorderType::Double => ("╠", "╣"),
                        BorderType::Thick
                        | BorderType::HeavyDoubleDashed
                        | BorderType::HeavyTripleDashed
                        | BorderType::HeavyQuadrupleDashed => ("┣", "┫"),
                        BorderType::QuadrantInside | BorderType::QuadrantOutside => {
                            (set.vertical_left, set.vertical_right)
                        }
                        _ => ("├", "┤"),
                    };
                    Block::bordered()
                        .border_set(set)
                        .border_style(theme.border)
                        .render(area, buf);
                    for x in area.left() + 1..area.right().saturating_sub(1) {
                        buf[(x, area.bottom() - 1)].set_fg(line);
                    }
                }
                Rect {
                    x: area.x + 4,
                    y: area.y + 1,
                    width: area.width.saturating_sub(7),
                    height: area.height.saturating_sub(1),
                }
            }
        };

        if !theme.has_borders() && bar.height > 1 {
            let rule = "─".repeat(bar.width as usize);
            buf.set_string(bar.x, bar.y + 1, rule, line);
        }

        let indent = matches!(state.layout, LayoutStyle::Minimal) as u16;
        let row = Rect {
            x: bar.x + indent,
            width: bar.width.saturating_sub(indent),
            height: 1,
            ..bar
        }
        .intersection(area);
        let count = match (state.search.is_ready(), state.get_legal_songs().len()) {
            (false, _) | (_, 0) => String::new(),
            (_, 1) => "1 song".to_string(),
            (_, n) => format!("{n} songs"),
        };
        let count = Line::from(count).fg(theme.text_muted).right_aligned();
        let slash = if typing {
            theme.accent
        } else {
            theme.text_muted
        };
        let query = Rect {
            x: row.x + 2,
            width: row.width.saturating_sub(count.width() as u16 + 3),
            ..row
        };
        let (text, cursor) = match typing {
            true => (
                Style::new().fg(theme.text_primary).bold(),
                Style::new().fg(theme.accent).reversed(),
            ),
            false => (Style::new().fg(theme.text_muted_lit()), Style::new()),
        };

        count.render(row, buf);
        Span::from("/").fg(slash).render(row, buf);

        let input = state.search.get_widget_mut();
        input.set_style(text);
        input.set_cursor_style(cursor);
        input.render(query, buf);
    }
}
