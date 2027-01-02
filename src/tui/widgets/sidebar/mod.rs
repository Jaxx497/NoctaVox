mod handler;

pub use handler::SideBarHandler;
use ratatui::{
    buffer::Buffer,
    layout::{Margin, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, Borders, HighlightSpacing, List, ListItem, Padding, Widget},
};

const KILL_WIDTH_ALBUM: u16 = 42;
const KILL_WIDTH_PLAYLIST: u16 = 25;

use crate::{
    theme::DisplayTheme,
    tui::widgets::tracklist::HEADER_HEIGHT,
    ui::{LayoutStyle, Root, UiState},
};

pub fn create_standard_list<'a>(
    list_items: Vec<ListItem<'a>>,
    area: Rect,
    block: Block<'a>,
) -> List<'a> {
    List::new(list_items)
        .block(block)
        .scroll_padding((area.height as f32 * 0.25) as usize)
        .highlight_spacing(HighlightSpacing::Always)
}

pub fn create_sidebar_block(state: &UiState, theme: &DisplayTheme) -> Block<'static> {
    let layout = &state.layout;
    match layout {
        LayoutStyle::Traditional => Block::bordered()
            .borders(theme.border_display)
            .border_type(theme.border_type)
            .border_style(theme.border)
            .bg(theme.bg)
            .padding(Padding {
                top: 1 + HEADER_HEIGHT + !theme.has_borders() as u16,
                ..get_padding(layout, theme.border_display)
            }),
        LayoutStyle::Minimal => Block::bordered()
            .borders(theme.border_display)
            .border_type(theme.border_type)
            .border_style(theme.border)
            .bg(theme.bg_global)
            .padding(get_padding(layout, theme.border_display)),
    }
}

/// Name, how many there are and how they're sorted.
fn title_parts(state: &UiState) -> (&'static str, usize, String) {
    let root = state.get_selected_root();
    let (count, sort) = match root {
        Root::Library => (
            state.albums.len(),
            format!(
                "{} {}",
                state.theme.icons().sort,
                state.nav.get_album_sort()
            ),
        ),
        Root::Playlist => (state.playlists.len(), String::new()),
    };
    (root.label(), count, sort.trim_end().to_string())
}

/// Lines up with the tracklist's title.
pub fn render_header(area: Rect, buf: &mut Buffer, state: &UiState, theme: &DisplayTheme) {
    if state.layout != LayoutStyle::Traditional {
        return;
    }
    let (name, count, sort) = title_parts(state);
    let room = Rect {
        y: area.y + 2,
        height: 2,
        ..area.inner(Margin::new(3, 0))
    };
    let title = name.fg(theme.text_primary).bold();
    // A count alone on the second line looks lost, so it joins the name.
    let lines = match sort.is_empty() {
        true => vec![Line::from_iter([
            title,
            format!(" {count}").fg(theme.text_muted),
        ])],
        false => vec![
            Line::from(title),
            Line::from(format!("{count} {sort}").fg(theme.text_muted)),
        ],
    };
    for (line, row) in lines.into_iter().zip(room.rows()) {
        line.centered().render(row, buf);
    }
}

fn get_padding(layout: &LayoutStyle, borders: Borders) -> Padding {
    let borders = borders != Borders::NONE;
    let v_pad = if borders { 0 } else { 1 };
    match layout {
        LayoutStyle::Traditional => Padding {
            left: 2,
            right: if borders { 2 } else { 3 },
            top: 1,
            bottom: 1,
        },
        LayoutStyle::Minimal => Padding {
            left: 2,
            right: if borders { 3 } else { 0 },
            top: v_pad,
            bottom: v_pad,
        },
    }
}
