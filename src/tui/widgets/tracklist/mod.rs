mod row;
mod song_table;

pub use song_table::SongTable;
use unicode_width::UnicodeWidthStr;

use crate::{
    theme::DisplayTheme,
    truncate_at_last_space,
    tui::widgets::tracklist::{row::CellFactory, song_table::cursor_on_marked},
    ui_state::{LayoutStyle, Mode, Pane, UiState},
};
use ratatui::{
    layout::{Constraint, Flex, HorizontalAlignment, Rect},
    style::{Style, Stylize},
    text::Line,
    widgets::{Block, Borders, Padding, Row, Table},
};

// max len of `XXm XXs` or `XXh XXm` format
const DURATION_SPACING: u16 = 7;
const COLUMN_SPACING: u16 = 2;
const SCROLL_PAD: f32 = 0.25;

pub(super) const TRAD_ROW_HEIGHT: u16 = 2;
pub(super) const TRAD_ROW_MARGIN: u16 = 1;
pub(super) const TRAD_ROW_STRIDE: u16 = TRAD_ROW_HEIGHT + TRAD_ROW_MARGIN;

const HEADER_HEIGHT: u16 = 3; // name, details, gap
const HEADER_MIN_PANE: u16 = 20;

pub(super) fn search_columns(width: u16) -> [u16; 2] {
    let room = width.saturating_sub(DURATION_SPACING + COLUMN_SPACING * 2);
    let title = room * 58 / 100;
    [title, room - title]
}

pub(super) fn get_widths(state: &UiState, width: u16) -> Vec<Constraint> {
    match state.get_mode() {
        Mode::Search => match state.layout {
            LayoutStyle::Traditional => {
                vec![Constraint::Fill(1), Constraint::Length(DURATION_SPACING)]
            }
            LayoutStyle::Minimal => {
                let [title, artist] = search_columns(width);
                [title, artist, DURATION_SPACING]
                    .map(Constraint::Length)
                    .to_vec()
            }
        },
        Mode::Power => match state.layout {
            LayoutStyle::Traditional => vec![
                Constraint::Ratio(3, 9),
                Constraint::Ratio(2, 9),
                Constraint::Ratio(2, 9),
                Constraint::Length(1),
                Constraint::Length(8),
            ],
            LayoutStyle::Minimal => {
                vec![
                    Constraint::Percentage(40),
                    Constraint::Percentage(30),
                    Constraint::Percentage(30),
                ]
            }
        },
        Mode::Library | Mode::Queue => match state.layout {
            LayoutStyle::Traditional => {
                let album = state.get_selected_album().is_some();
                let w: u16 = if let Some((idx, song)) =
                    state.get_legal_songs().iter().enumerate().next_back()
                {
                    CellFactory::track_disc_super(&state.layout, song, idx, album).width() as u16
                } else {
                    3
                };

                vec![
                    Constraint::Length(w),
                    Constraint::Fill(1),
                    Constraint::Length(DURATION_SPACING),
                ]
            }
            LayoutStyle::Minimal => {
                let count = state.get_legal_songs().len();
                let digits = count.checked_ilog10().unwrap_or(0) + 2;
                vec![
                    Constraint::Length(digits as u16),
                    Constraint::Fill(1),
                    Constraint::Length(1),
                    Constraint::Length(DURATION_SPACING),
                ]
            }
        },
        _ => Vec::new(),
    }
}

pub fn get_keymaps(mode: &Mode, decorator: &str) -> String {
    match mode {
        Mode::Search => {
            format!(" [q]ueue {decorator} [a]dd to playlist {decorator} [/] edit search ")
        }
        Mode::Library | Mode::Queue => {
            format!(" [q]ueue {decorator} [a]dd to playlist {decorator} [x] remove ")
        }
        _ => format!(" [q]ueue {decorator} [a]dd to playlist "),
    }
}

pub fn create_standard_table<'a>(
    rows: Vec<Row<'a>>,
    state: &UiState,
    theme: &DisplayTheme,
    block: Block<'a>,
    width: u16,
) -> Table<'a> {
    let widths = get_widths(state, width);
    let highlight_style = match state.get_pane() {
        Pane::TrackList if cursor_on_marked(state) => Style::new().bg(theme.cursor_on_marked_bg()),
        Pane::TrackList => Style::new().bg(theme.cursor_bg()),
        _ => Style::new(),
    };

    Table::new(rows, widths)
        .block(block)
        .column_spacing(COLUMN_SPACING)
        .flex(Flex::SpaceBetween)
        .row_highlight_style(highlight_style)
}

pub(super) fn create_table_block(
    state: &UiState,
    theme: &DisplayTheme,
    area: Rect,
) -> Block<'static> {
    let mode = state.get_mode();
    let pane = state.get_pane();
    let decorator = &state.theme.icons().decorator;

    let title = get_title(state, theme, area).centered();
    let keymaps = match pane {
        Pane::TrackList => get_keymaps(mode, decorator),
        Pane::Search => match (state.search.is_ready(), state.get_legal_songs().is_empty()) {
            (false, _) => " esc  close ".to_string(),
            (true, true) => String::default(),
            (true, false) => format!(" enter  browse results {decorator} esc  close "),
        },
        _ => String::default(),
    }
    .fg(theme.text_muted)
    .into_centered_line();

    let ms_count = match state.get_multi_select_indices().len() {
        0 => Line::default(),
        x => format!("{x:>3} {} ", state.theme.icons().selected)
            .fg(theme.border)
            .into(),
    };

    let border = match pane {
        Pane::Search => state.theme.get_display_theme(false).border,
        _ => theme.border,
    };

    match state.layout {
        LayoutStyle::Traditional => Block::bordered()
            .borders(match mode {
                Mode::Search => theme.border_display - Borders::TOP,
                _ => theme.border_display,
            })
            .border_type(theme.border_type)
            .border_style(border)
            .title_top(title)
            .title_bottom(keymaps)
            .title_bottom(ms_count.left_aligned())
            .padding(get_padding(state, theme, area))
            .bg(theme.bg),

        LayoutStyle::Minimal => Block::bordered()
            .borders(theme.border_display)
            .border_type(theme.border_type)
            .border_style(border)
            .padding(get_padding(state, theme, area))
            .bg(theme.bg_global),
    }
}

pub fn create_empty_block(theme: &DisplayTheme, title: &str) -> Block<'static> {
    Block::bordered()
        .borders(theme.border_display)
        .border_type(theme.border_type)
        .border_style(theme.border)
        .title_top(format!(" {} ", title))
        .title_alignment(HorizontalAlignment::Center)
        .bg(theme.bg)
}

/// The two-line title only fits in taller panes. Shorter ones put it on the top edge.
pub(super) fn has_header(state: &UiState, area: Rect) -> bool {
    state.layout == LayoutStyle::Traditional
        && matches!(state.get_mode(), Mode::Library | Mode::Queue)
        && area.height >= HEADER_MIN_PANE
}

/// Album over `artist · year`. Playlists and the queue only have a name.
pub(super) fn title_lines(state: &UiState, theme: &DisplayTheme, width: u16) -> [Line<'static>; 2] {
    let fit = |s: &str, room: usize| match s.width() > room {
        true => truncate_at_last_space(s, room.saturating_sub(1)) + "…",
        false => s.to_string(),
    };

    let mut year = String::new();
    let (name, artist) = if *state.get_mode() == Mode::Queue {
        ("Queue".to_string(), String::new())
    } else if let Some(album) = state.get_selected_album() {
        if let Some(y) = album.year.filter(|y| *y != 0) {
            year = format!(" · {y}");
        }
        let name = match album.title.is_empty() {
            true => "[Unknown Album]".to_string(),
            false => album.title.to_string(),
        };
        (name, album.get_album_artist().to_string())
    } else if let Some(playlist) = state.get_selected_playlist() {
        (playlist.name.clone(), String::new())
    } else if let Some(artist) = state.get_selected_group_label() {
        ("All tracks".to_string(), artist.to_string())
    } else {
        Default::default()
    };

    let width = width as usize;
    let artist = fit(&artist, width.saturating_sub(year.width()));
    [
        Line::from(fit(&name, width).fg(theme.text_primary).bold()),
        Line::from_iter([artist.fg(theme.text_secondary), year.fg(theme.text_muted)]),
    ]
}

/// What goes on the pane's top edge.
fn get_title(state: &UiState, theme: &DisplayTheme, area: Rect) -> Line<'static> {
    if state.layout == LayoutStyle::Minimal
        || *state.get_mode() == Mode::Search
        || has_header(state, area)
    {
        return Line::default();
    }

    // Half each for the name and details, less the corners, spaces and dot.
    let half = area.width.saturating_sub(7) / 2;
    let [mut title, details] = title_lines(state, theme, half);
    title.spans.insert(0, " ".into());
    if details.width() > 0 {
        title.push_span(" · ".fg(theme.text_muted));
        title.spans.extend(details.spans);
    }
    title.push_span(" ");
    title
}

pub(super) fn scroll_offset(
    total: usize,
    capacity: usize,
    selected: usize,
    offset: usize,
) -> usize {
    if total == 0 {
        return 0;
    }
    let pad = ((capacity as f32 * SCROLL_PAD) as usize).min(capacity.saturating_sub(1) / 2);

    let mut offset = offset;
    if selected < offset + pad {
        offset = selected.saturating_sub(pad);
    }
    if selected + pad >= offset + capacity {
        offset = selected + pad + 1 - capacity;
    }
    offset.min(total.saturating_sub(capacity))
}

fn get_padding(state: &UiState, theme: &DisplayTheme, area: Rect) -> Padding {
    match state.layout {
        LayoutStyle::Traditional if *state.get_mode() == Mode::Search => {
            let border = theme.has_borders() as u16;
            Padding::new(4 - border, 3 - border, 0, 1)
        }
        LayoutStyle::Traditional => {
            let lead = match has_header(state, area) {
                true => 1 + HEADER_HEIGHT,
                false => 1,
            };
            let rows = state.get_legal_songs().len() * TRAD_ROW_STRIDE as usize;
            let ink = lead as usize + rows.saturating_sub(TRAD_ROW_MARGIN as usize);
            // The top and bottom edges hold titles, with or without borders.
            let avail = area.height.saturating_sub(2) as usize;
            let border = theme.has_borders() as u16;

            Padding {
                left: 4 - border,
                right: 3 - border,
                top: lead + (avail.saturating_sub(ink) / 2) as u16,
                bottom: 1,
            }
        }
        LayoutStyle::Minimal => Padding {
            left: 3,
            right: if theme.has_borders() { 3 } else { 0 },
            top: if theme.has_borders() { 0 } else { 1 },
            bottom: if theme.has_borders() { 0 } else { 1 },
        },
    }
}
