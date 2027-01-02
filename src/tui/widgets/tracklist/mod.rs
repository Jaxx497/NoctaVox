mod row;
mod song_table;

pub use song_table::SongTable;
use unicode_width::UnicodeWidthStr;

use crate::{
    DurationStyle, SimpleSong, count_of, get_readable_duration,
    library::{FileType, SongInfo},
    theme::{DisplayTheme, fade_into, fade_out},
    tui::widgets::tracklist::song_table::cursor_on_marked,
    ui::{LayoutStyle, Mode, Pane, Root, RowKind, UiState},
};
use ratatui::{
    layout::{Constraint, Flex, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Row, Table},
};

// max len of `XXm XXs` or `XXh XXm` format
const DURATION_SPACING: u16 = 7;
const COLUMN_SPACING: u16 = 2;
const ICON_WIDTH: u16 = 1;
const MEASURED_SONGS: usize = 1024; // keeps huge lists cheap to draw
const QUEUE_NUMBER_MIN_WIDTH: u16 = 50;
const SCROLL_PAD: f32 = 0.25;
const BADGE_BG: f32 = 0.24;
const BADGE_GAP_MIN_HEIGHT: u16 = 28;

pub(super) const TRAD_ROW_HEIGHT: u16 = 2;
pub(super) const TRAD_ROW_MARGIN: u16 = 1;
pub(super) const TRAD_ROW_STRIDE: u16 = TRAD_ROW_HEIGHT + TRAD_ROW_MARGIN;

pub(super) const HEADER_HEIGHT: u16 = 3; // name, details, gap

// The playing or queued icon left of the time. Narrow lists have no room for its number.
pub(super) fn status_width(width: u16) -> u16 {
    match width >= QUEUE_NUMBER_MIN_WIDTH {
        true => 4,
        false => 2,
    }
}

pub(super) fn trad_right_width(width: u16) -> u16 {
    status_width(width) + 1 + DURATION_SPACING
}

// Long titles borrow the room that the artists don't use.
fn name_columns(state: &UiState, room: u16) -> [u16; 2] {
    let songs = state.get_legal_songs();
    let longest = |field: fn(&SimpleSong) -> &str| {
        let widths = songs.iter().take(MEASURED_SONGS).map(|s| field(s).width());
        widths.max().unwrap_or(0)
    };
    let base = room * 58 / 100;
    let artist = longest(SimpleSong::get_artist).min((room - base) as usize) as u16;
    let title =
        longest(SimpleSong::get_title).clamp(base as usize, (room - artist) as usize) as u16;
    [title, room - title]
}

pub(super) fn get_widths(state: &UiState, width: u16) -> Vec<Constraint> {
    match state.get_mode() {
        Mode::Search => match state.single_line_rows() {
            false => {
                vec![
                    Constraint::Fill(1),
                    Constraint::Length(trad_right_width(width)),
                ]
            }
            true => {
                let others = ICON_WIDTH + DURATION_SPACING + COLUMN_SPACING * 3;
                let [title, artist] = name_columns(state, width.saturating_sub(others));
                [title, artist, ICON_WIDTH, DURATION_SPACING]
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
        Mode::Library | Mode::Queue => {
            let number = number_width(state);
            let right = trad_right_width(width);
            match (&state.layout, state.single_line_rows()) {
                (LayoutStyle::Minimal, _) => vec![
                    Constraint::Length(number + 1),
                    Constraint::Fill(1),
                    Constraint::Length(ICON_WIDTH),
                    Constraint::Length(DURATION_SPACING),
                ],
                (LayoutStyle::Traditional, true) => {
                    let others = number + right + COLUMN_SPACING * 3;
                    let [title, artist] = name_columns(state, width.saturating_sub(others));
                    [number, title, artist, right]
                        .map(Constraint::Length)
                        .to_vec()
                }
                (LayoutStyle::Traditional, false) => vec![
                    Constraint::Length(number),
                    Constraint::Fill(1),
                    Constraint::Length(right),
                ],
            }
        }
        _ => Vec::new(),
    }
}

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
    columns: &[u16],
) -> Table<'a> {
    let highlight_style = match state.get_pane() {
        Pane::TrackList if cursor_on_marked(state) => Style::new().bg(theme.cursor_on_marked_bg()),
        Pane::TrackList => Style::new().bg(theme.cursor_bg()),
        _ => Style::new(),
    };

    Table::new(rows, columns.iter().copied())
        .block(block)
        .column_spacing(COLUMN_SPACING)
        .flex(Flex::SpaceBetween)
        .row_highlight_style(highlight_style)
}

pub(super) fn create_table_block(
    state: &UiState,
    theme: &DisplayTheme,
    area: Rect,
    header: usize,
) -> Block<'static> {
    let mode = state.get_mode();
    let pane = state.get_pane();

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
            .title_top("") // keeps the top row free in themes without borders
            .padding(get_padding(state, theme, area, header))
            .bg(theme.bg),

        LayoutStyle::Minimal => Block::bordered()
            .borders(theme.border_display)
            .border_type(theme.border_type)
            .border_style(border)
            .padding(get_padding(state, theme, area, header))
            .bg(theme.bg_global),
    }
}

pub(super) fn has_header(state: &UiState) -> bool {
    state.layout == LayoutStyle::Traditional
        && matches!(state.get_mode(), Mode::Library | Mode::Queue)
}

pub(super) fn header_lines(
    state: &UiState,
    theme: &DisplayTheme,
    width: u16,
    height: u16,
) -> Vec<Line<'static>> {
    let room = width as usize;
    let fade = |name, room| Line::from(fade_out(name, room, theme.bg, theme.dark));
    let title = |name: &str| fade(name.to_string().fg(theme.text_primary).bold(), room);
    let artist = |name: &str, room| fade(name.to_string().fg(theme.text_secondary), room);

    let mut lines = if *state.get_mode() == Mode::Queue {
        vec![title("Queue")]
    } else if let Some(name) = state.get_selected_group_label() {
        let mut line = title("All tracks by ");
        let left = room.saturating_sub(line.width());
        line.extend(artist(&name, left).spans.into_iter().map(Stylize::bold));
        vec![line]
    } else if let Some(album) = state.get_selected_album() {
        let year = album.known_year().map_or(String::new(), |y| {
            format!(" {} {y}", state.theme.icons().decorator)
        });
        let mut details = artist(&album.artist, room.saturating_sub(year.width()));
        details.push_span(year.fg(theme.text_muted));
        vec![title(album.display_title()), details]
    } else if let Some(playlist) = state.get_selected_playlist() {
        vec![title(&playlist.name)]
    } else if !state.get_legal_songs().is_empty() {
        vec![title(state.get_selected_root().songs_label())]
    } else {
        return Vec::new();
    };

    if !state.get_legal_songs().is_empty() {
        if height >= BADGE_GAP_MIN_HEIGHT {
            lines.push(Line::default());
        }
        lines.push(badges(state, theme, room));
    }
    lines
}

fn badges(state: &UiState, theme: &DisplayTheme, width: usize) -> Line<'static> {
    let songs = state.get_legal_songs();
    let rate = songs[0].sample_rate.filter(|r| *r != 0);

    let mut labels = Vec::new();
    if let Some(format) = shared_format(state).filter(|_| by_album(state)) {
        let mut label = format.to_str().to_uppercase();
        if let Some(hz) = rate.filter(|_| songs.iter().all(|s| s.sample_rate == rate)) {
            label += &format!(" {} kHz", hz as f32 / 1000.0);
        }
        labels.push(label);
    }
    labels.push(count_of(songs.len(), "track"));
    labels.push(get_readable_duration(
        state.get_legal_songs_dur(),
        DurationStyle::Clean,
    ));

    let mut line = Line::default();
    for label in labels {
        let gap = if line.spans.is_empty() { "" } else { " " };
        if line.width() + gap.len() + label.width() + 2 > width {
            break;
        }
        line.push_span(gap);
        line.push_span(badge(&label, theme));
    }
    line
}

pub(super) fn badge(label: &str, theme: &DisplayTheme) -> Span<'static> {
    let color = match theme.accent {
        Color::Reset => theme.text_muted,
        accent => accent,
    };
    let bg = fade_into(theme.bg, theme.dark, color, BADGE_BG);
    format!(" {label} ").fg(theme.text_primary).bg(bg)
}

fn by_album(state: &UiState) -> bool {
    *state.get_mode() == Mode::Library
        && (state.get_selected_album().is_some() || state.get_selected_group_label().is_some())
}

pub(super) fn all_playlists(state: &UiState) -> bool {
    *state.get_mode() == Mode::Library
        && matches!(
            state.selected_row().map(|r| &r.kind),
            Some(RowKind::Category(Root::Playlist))
        )
}

// The songs that get a heading above them. None if it's all one album and disc.
pub(super) fn section_starts(state: &UiState) -> Vec<usize> {
    if all_playlists(state) {
        let mut next = 0;
        let playlists = state.playlists.values().filter(|p| !p.is_empty());
        return playlists
            .map(|p| {
                next += p.len();
                next - p.len()
            })
            .collect();
    }
    if !by_album(state) {
        return Vec::new();
    }
    let songs = state.get_legal_songs();
    let section = |i: usize| (songs[i].album_id, songs[i].disc());
    let starts: Vec<usize> = (0..songs.len())
        .filter(|&i| i == 0 || section(i) != section(i - 1))
        .collect();
    match starts.len() {
        1 => Vec::new(),
        _ => starts,
    }
}

// Songs with a missing or zero track number use their place on the disc.
// Empty for lists that count from the top, like a playlist or the queue.
pub(super) fn track_numbers(state: &UiState) -> Vec<u32> {
    let tagged = by_album(state);
    if !tagged && !all_playlists(state) {
        return Vec::new();
    }
    let starts = section_starts(state);
    let mut place = 0;
    (state.get_legal_songs().iter().enumerate())
        .map(|(i, s)| {
            place = match starts.binary_search(&i) {
                Ok(_) => 1,
                Err(_) => place + 1,
            };
            s.track_no.filter(|t| tagged && *t != 0).unwrap_or(place)
        })
        .collect()
}

fn number_width(state: &UiState) -> u16 {
    let highest = (track_numbers(state).into_iter().max())
        .unwrap_or_else(|| state.get_legal_songs().len() as u32);
    highest.checked_ilog10().unwrap_or(0).max(1) as u16 + 1
}

// The heading and a blank line. The blank goes below the heading on tall rows, which already have one above.
pub(super) fn section_margin(state: &UiState, song: usize) -> u16 {
    1 + (song > 0 || !state.single_line_rows()) as u16
}

pub(super) fn shared_format(state: &UiState) -> Option<FileType> {
    let mut formats = (state.get_legal_songs().iter()).map(|s| s.filetype);
    let first = formats.next()?;
    formats.all(|f| f == first).then_some(first)
}

pub fn section_lines(state: &UiState) -> usize {
    (section_starts(state).into_iter())
        .map(|i| section_margin(state, i) as usize)
        .sum()
}

// Keeps the cursor SCROLL_PAD away from the edges, without scrolling past either end.
// `height` is how many lines each song takes up, `gap` how many of them are blank at the end.
pub(super) fn scroll_offset(
    total: usize,
    room: u16,
    selected: usize,
    offset: usize,
    gap: u16,
    height: impl Fn(usize) -> u16,
) -> usize {
    let Some(last) = total.checked_sub(1) else {
        return 0;
    };
    let first_within = |mut song: usize, mut lines: u16| {
        while song > 0 && height(song - 1) <= lines {
            lines -= height(song - 1);
            song -= 1;
        }
        song
    };
    let first_fitting = |song| first_within(song, room.saturating_sub(height(song) - gap));

    let pad = (room as f32 * SCROLL_PAD) as u16;
    let (mut below, mut lines) = (selected, pad);
    while below < last && height(below + 1) <= lines {
        below += 1;
        lines -= height(below);
    }
    offset
        .min(first_within(selected, pad))
        .max(first_fitting(below))
        .min(first_fitting(last))
        .min(selected)
}

// Minimal's track numbers sit on the left edge, which leaves no room for the cursor's mark.
// Blank theme colors have no highlight to show instead, so they keep the mark.
pub(super) fn numbers_on_edge(state: &UiState, theme: &DisplayTheme) -> bool {
    state.layout == LayoutStyle::Minimal
        && !theme.has_borders()
        && theme.cursor_bg() != theme.bg
        && matches!(state.get_mode(), Mode::Library | Mode::Queue)
}

fn get_padding(state: &UiState, theme: &DisplayTheme, area: Rect, header: usize) -> Padding {
    match state.layout {
        LayoutStyle::Traditional
            if *state.get_mode() == Mode::Search || state.get_legal_songs().is_empty() =>
        {
            let border = theme.has_borders() as u16;
            Padding::new(4 - border, 3 - border, 0, 1)
        }
        LayoutStyle::Traditional => {
            // At least as tall as the sidebar's header, so both lists start on the same row.
            let lead = match has_header(state) {
                true => 1 + HEADER_HEIGHT.max(header as u16 + 1),
                false => 1,
            };
            let songs = state.get_legal_songs().len();
            let rows = (songs * TRAD_ROW_STRIDE as usize).saturating_sub(TRAD_ROW_MARGIN as usize);
            let ink = lead as usize + rows + section_lines(state);
            // The top and bottom edges hold titles, with or without borders.
            let avail = area.height.saturating_sub(2) as usize;
            let center = match state.single_line_rows() {
                true => 0,
                false => avail.saturating_sub(ink) / 2,
            };
            let border = theme.has_borders() as u16;

            Padding {
                left: 4 - border,
                right: 3 - border,
                top: lead + center as u16,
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
