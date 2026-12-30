use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::Line,
    widgets::{Paragraph, StatefulWidget, Widget},
};

use crate::{
    key_handler::{HelpSection, help_sections},
    theme::{DisplayTheme, fade_edges},
    tui::widgets::popup::{FRAME_Y, popup_frame},
    ui_state::UiState,
};

pub struct KeymapGuide;

const COLUMN: u16 = 44;
const KEYS: usize = 14;
const GAP: usize = 2;

impl StatefulWidget for KeymapGuide {
    type State = UiState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let theme = state.theme.get_display_theme(true);
        let sections = help_sections(&state.popup.cached);
        let height = |s: &[&HelpSection]| s.iter().map(|s| s.keys.len() + 2).sum::<usize>();

        let wide = area.width >= COLUMN * 2 + 12;
        let split = match wide {
            true => (1..sections.len())
                .min_by_key(|&i| height(&sections[..i]).max(height(&sections[i..])))
                .unwrap_or(sections.len()),
            false => sections.len(),
        };
        let columns = [&sections[..split], &sections[split..]].map(|s| column(s, theme));
        let rows = columns.iter().map(|c| c.len()).max().unwrap_or(0);

        let width = if wide { COLUMN * 2 + 2 } else { COLUMN };
        let scrolls = rows as u16 + FRAME_Y * 2 + 2 > area.height;
        let hints: &[_] = if scrolls { &[("j k", "scroll")] } else { &[] };
        let inner = popup_frame(area, buf, theme, "Keys", hints, (width, rows as u16));

        let max_scroll = rows.saturating_sub(inner.height as usize);
        let offset = state
            .popup
            .selection
            .selected()
            .unwrap_or(0)
            .min(max_scroll);
        state.popup.selection.select(Some(offset));

        let halves: [Rect; 2] = match wide {
            true => inner.layout(&Layout::horizontal([Constraint::Fill(1); 2]).spacing(2)),
            false => [inner, Rect::ZERO],
        };
        for (lines, area) in columns.into_iter().zip(halves) {
            Paragraph::new(lines)
                .scroll((offset as u16, 0))
                .render(area, buf);
        }
        fade_edges(buf, inner, theme.bg, offset > 0, offset < max_scroll);
    }
}

fn column(sections: &[&HelpSection], theme: &DisplayTheme) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    for section in sections {
        if !lines.is_empty() {
            lines.push(Line::default());
        }
        lines.push(Line::from(section.title.fg(theme.text_primary).bold()));
        for key in section.keys {
            lines.push(Line::from_iter([
                format!("{:<1$}", key.label, KEYS + GAP).fg(theme.accent),
                key.desc.fg(theme.text_muted_lit),
            ]));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_state::Pane;
    use unicode_width::UnicodeWidthStr;

    #[test]
    fn keys_fit_their_columns() {
        let room = COLUMN as usize - KEYS - GAP;
        for key in help_sections(&Pane::TrackList).iter().flat_map(|s| s.keys) {
            assert!(key.label.width() <= KEYS, "{}", key.label);
            assert!(key.desc.width() <= room, "{}", key.desc);
        }
    }
}
