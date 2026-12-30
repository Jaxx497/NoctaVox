use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Margin, Rect},
    style::{Style, Stylize},
    text::{Line, Text},
    widgets::{Block, Clear, List, ListState, Padding, StatefulWidget, Widget},
};
use ratatui_textarea::TextArea;
use unicode_width::UnicodeWidthStr;

use crate::{
    theme::{DisplayTheme, fade_edges, fade_out, paint_cursor},
    tui::{
        ErrorMsg,
        widgets::{KeymapGuide, PlaylistPopup, RootManager, ThemeManager, UserStats},
    },
    ui_state::{PopupType, UiState},
};

pub struct PopupManager;
impl StatefulWidget for PopupManager {
    type State = UiState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        match &state.popup.current {
            PopupType::Stats => UserStats.render(area, buf, state),
            PopupType::Playlist(_) => PlaylistPopup.render(area, buf, state),
            PopupType::Settings(_) => RootManager.render(area, buf, state),
            PopupType::ThemeManager => ThemeManager.render(area, buf, state),
            PopupType::KeymapGuide => KeymapGuide.render(area, buf, state),
            PopupType::Error(_) => ErrorMsg.render(area, buf, state),
            PopupType::None => (),
        }
    }
}

/// What the border and padding take from each side when a window is tight.
pub(super) const FRAME_X: u16 = 4;
pub(super) const FRAME_Y: u16 = 2;
const PAD_X: u16 = 5;
const PAD_Y: u16 = 2;
/// Shorter windows drop the empty rows inside the border.
const PAD_MIN_HEIGHT: u16 = 14;
const MIN_WIDTH: u16 = 40;

const LIST_MAX_WIDTH: usize = 60;
/// Leaves the app visible behind the list, so themes can be previewed.
const LIST_MAX_ROWS: usize = 12;

pub(super) type Hint = (&'static str, &'static str);

/// Draws an empty popup just big enough for its content, and returns the room inside.
pub(super) fn popup_frame(
    area: Rect,
    buf: &mut Buffer,
    theme: &DisplayTheme,
    title: &str,
    hints: &[Hint],
    (width, height): (u16, u16),
) -> Rect {
    let mut keys = Line::default();
    for (key, label) in hints {
        if !keys.spans.is_empty() {
            keys.push_span("─".fg(theme.border));
        }
        keys.push_span(format!(" {key} ").fg(theme.accent));
        keys.push_span(format!("{label} ").fg(theme.text_muted_lit));
    }

    let room = area.inner(Margin::new(1, 1));
    let width = width.max(keys.width() as u16).max(MIN_WIDTH);
    let pad_x = (room.width.saturating_sub(width + 2) / 2).clamp(FRAME_X - 1, PAD_X);
    let pad_min = (FRAME_Y - 1) * (area.height >= PAD_MIN_HEIGHT) as u16;
    let pad_y = (room.height.saturating_sub(height + 2) / 2).clamp(pad_min, PAD_Y);
    let area = room.centered(
        Constraint::Length((width + pad_x * 2 + 2).min(room.width)),
        Constraint::Length((height + pad_y * 2 + 2).min(room.height)),
    );
    Clear.render(area, buf);

    let block = Block::bordered()
        .border_type(theme.border_type)
        .border_style(theme.border)
        .title(format!(" {title} "))
        .title_bottom(keys)
        .title_alignment(Alignment::Center)
        .padding(Padding::symmetric(pad_x, pad_y))
        .bg(theme.bg);
    let inner = block.inner(area);
    block.render(area, buf);
    inner
}

pub(super) fn popup_list(
    area: Rect,
    buf: &mut Buffer,
    theme: &DisplayTheme,
    title: &str,
    hints: &[Hint],
    names: Vec<String>,
    state: &mut ListState,
) {
    let count = names.len();
    let longest = names.iter().map(|n| n.width()).max().unwrap_or(0);
    let width = longest.min(LIST_MAX_WIDTH) as u16;
    let size = (width, count.min(LIST_MAX_ROWS) as u16);
    let inner = popup_frame(area, buf, theme, title, hints, size);
    popup_rows(inner, buf, theme, names, state);
}

/// The scrolling rows of a list popup.
pub(super) fn popup_rows(
    inner: Rect,
    buf: &mut Buffer,
    theme: &DisplayTheme,
    names: Vec<String>,
    state: &mut ListState,
) {
    let count = names.len();
    let room = inner.width as usize;
    let list = List::new(names.into_iter().map(|name| {
        let name = name.fg(theme.text_muted_lit);
        Line::from(fade_out(name, room, theme.bg, theme.dark))
    }))
    .highlight_style(Style::new().fg(theme.text_primary).bold())
    .scroll_padding(inner.height as usize / 3);

    let last = count.saturating_sub(inner.height as usize);
    *state.offset_mut() = state.offset().min(last);
    StatefulWidget::render(list, inner, buf, state);
    let offset = state.offset();
    fade_edges(buf, inner, theme.bg, offset > 0, offset < last);

    if let Some(row) = state.selected() {
        let bar = Rect {
            y: inner.y + row.saturating_sub(offset) as u16,
            height: 1,
            ..inner.outer(Margin::new(2, 0))
        };
        paint_cursor(buf, bar, theme.cursor_bg(), theme.bg, theme.accent, true);
    }
}

pub(super) fn popup_input(
    area: Rect,
    buf: &mut Buffer,
    theme: &DisplayTheme,
    title: &str,
    hints: &[Hint],
    (label, width): (Line, u16),
    input: &mut TextArea<'static>,
) {
    let inner = popup_frame(area, buf, theme, title, hints, (width, 4));
    let [label_row, _, input_row, rule_row] = inner.layout(&Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ]));

    label.fg(theme.text_muted_lit).render(label_row, buf);
    text_field((input_row, rule_row), buf, theme, input, true);
}

/// One input row and the line under it, lit while it's being typed in.
pub(super) fn text_field(
    (input_row, rule_row): (Rect, Rect),
    buf: &mut Buffer,
    theme: &DisplayTheme,
    input: &mut TextArea<'static>,
    focused: bool,
) {
    let cursor = match focused {
        true => Style::new().fg(theme.accent).reversed(),
        false => Style::new(),
    };
    input.set_style(Style::new().fg(theme.text_primary).bold());
    input.set_cursor_style(cursor);
    input.set_placeholder_style(Style::new().fg(theme.text_muted));
    input.render(input_row, buf);

    let color = if focused { theme.accent } else { theme.border };
    "─"
        .repeat(rule_row.width as usize)
        .fg(color)
        .render(rule_row, buf);
}

pub(super) fn popup_confirm(
    area: Rect,
    buf: &mut Buffer,
    theme: &DisplayTheme,
    title: &str,
    hints: &[Hint],
    (question, name, note): (&str, &str, &str),
) {
    let widest = [question, name, note].map(|t| t.width()).into_iter().max();
    let width = widest.unwrap_or(0).min(LIST_MAX_WIDTH) as u16;
    let size = (width, if note.is_empty() { 2 } else { 4 });
    let inner = popup_frame(area, buf, theme, title, hints, size);

    let name = name.to_string().fg(theme.accent);
    Text::from(vec![
        Line::from(question).fg(theme.text_primary),
        fade_out(name, inner.width as usize, theme.bg, theme.dark).into(),
        Line::default(),
        Line::from(note).fg(theme.text_muted_lit),
    ])
    .centered()
    .render(inner, buf);
}
