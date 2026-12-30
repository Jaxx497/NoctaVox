mod row;
mod song_table;

pub use song_table::SongTable;
use unicode_width::UnicodeWidthStr;

use crate::{
    theme::{DisplayTheme, fade_out},
    tui::widgets::tracklist::{row::CellFactory, song_table::cursor_on_marked},
    ui_state::{LayoutStyle, Mode, Pane, UiState},
};
use ratatui::{
    layout::{Constraint, Flex, Layout, Rect},
    style::{Style, Stylize},
    text::Line,
    widgets::{Block, Borders, Padding, Row, Table},
};

// max len of `XXm XXs` or `XXh XXm` format
const DURATION_SPACING: u16 = 7;
const COLUMN_SPACING: u16 = 2;
const QUEUE_NUMBER_MIN_WIDTH: u16 = 50;
const SCROLL_PAD: f32 = 0.25;

pub(super) const TRAD_ROW_HEIGHT: u16 = 2;
pub(super) const TRAD_ROW_MARGIN: u16 = 1;
pub(super) const TRAD_ROW_STRIDE: u16 = TRAD_ROW_HEIGHT + TRAD_ROW_MARGIN;

pub(super) const HEADER_HEIGHT: u16 = 3; // name, details, gap
pub(super) const HEADER_MIN_PANE: u16 = 20;

/// Room for the playing or queued icon left of the time. Narrow lists drop the number.
pub(super) fn status_width(width: u16) -> u16 {
    match width >= QUEUE_NUMBER_MIN_WIDTH {
        true => 4,
        false => 2,
    }
}

pub(super) fn trad_right_width(width: u16) -> u16 {
    status_width(width) + 1 + DURATION_SPACING
}

pub(super) fn search_columns(width: u16) -> [u16; 2] {
    let room = width.saturating_sub(DURATION_SPACING + COLUMN_SPACING * 2);
    let title = room * 58 / 100;
    [title, room - title]
}

pub(super) fn get_widths(state: &UiState, width: u16) -> Vec<Constraint> {
    match state.get_mode() {
        Mode::Search => match state.layout {
            LayoutStyle::Traditional => {
                vec![
                    Constraint::Fill(1),
                    Constraint::Length(trad_right_width(width)),
                ]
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
                    Constraint::Length(trad_right_width(width)),
                ]
            }
            LayoutStyle::Minimal => {
                let count = state.get_legal_songs().len();
                // Track numbers have two digits, even on short albums.
                let digits = count.checked_ilog10().unwrap_or(0).max(1) + 2;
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

/// The widths the table gives its columns.
pub(super) fn column_widths(state: &UiState, width: u16) -> Vec<u16> {
    Layout::horizontal(get_widths(state, width))
        .flex(Flex::SpaceBetween)
        .spacing(COLUMN_SPACING)
        .split(Rect::new(0, 0, width, 1))
        .iter()
        .map(|column| column.width)
        .collect()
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

    let title = get_title(state, theme, area).centered();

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

/// The two-line title only fits in taller panes. Shorter ones put it on the top edge.
pub(super) fn has_header(state: &UiState, area: Rect) -> bool {
    state.layout == LayoutStyle::Traditional
        && matches!(state.get_mode(), Mode::Library | Mode::Queue)
        && area.height >= HEADER_MIN_PANE
}

/// Album over artist and year. Playlists and the queue only have a name.
pub(super) fn title_lines(state: &UiState, theme: &DisplayTheme, width: u16) -> [Line<'static>; 2] {
    let mut year = String::new();
    let (name, artist) = if *state.get_mode() == Mode::Queue {
        ("Queue".to_string(), String::new())
    } else if let Some(album) = state.get_selected_album() {
        if let Some(y) = album.year.filter(|y| *y != 0) {
            year = format!(" {} {y}", state.theme.icons().decorator);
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
    let fade = |name, room| Line::from(fade_out(name, room, theme.bg, theme.dark));
    let mut details = fade(
        artist.fg(theme.text_secondary),
        width.saturating_sub(year.width()),
    );
    details.push_span(year.fg(theme.text_muted));
    [fade(name.fg(theme.text_primary).bold(), width), details]
}

/// What goes on the pane's top edge.
fn get_title(state: &UiState, theme: &DisplayTheme, area: Rect) -> Line<'static> {
    if state.layout == LayoutStyle::Minimal
        || *state.get_mode() == Mode::Search
        || has_header(state, area)
    {
        return Line::default();
    }

    // Half each for the name and details, less the corners, spaces and decorator.
    let decorator = format!(" {} ", state.theme.icons().decorator);
    let half = area.width.saturating_sub(4 + decorator.width() as u16) / 2;
    let [mut title, details] = title_lines(state, theme, half);
    title.spans.insert(0, " ".into());
    if details.width() > 0 {
        title.push_span(decorator.fg(theme.text_muted));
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

/// Minimal's track numbers sit on the left edge, which leaves no room for the cursor's mark.
/// Blank theme colors have no highlight to show instead, so they keep the mark.
pub(super) fn numbers_on_edge(state: &UiState, theme: &DisplayTheme) -> bool {
    state.layout == LayoutStyle::Minimal
        && !theme.has_borders()
        && theme.cursor_bg() != theme.bg
        && matches!(state.get_mode(), Mode::Library | Mode::Queue)
}

fn get_padding(state: &UiState, theme: &DisplayTheme, area: Rect) -> Padding {
    match state.layout {
        LayoutStyle::Traditional
            if *state.get_mode() == Mode::Search || state.get_legal_songs().is_empty() =>
        {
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
            left: match numbers_on_edge(state, theme) {
                true => 0,
                false => 3,
            },
            right: if theme.has_borders() { 3 } else { 0 },
            top: if theme.has_borders() { 0 } else { 1 },
            bottom: if theme.has_borders() { 0 } else { 1 },
        },
    }
}
