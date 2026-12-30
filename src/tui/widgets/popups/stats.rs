use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::Line,
    widgets::{Paragraph, StatefulWidget, Widget},
};
use std::sync::Arc;
use unicode_width::UnicodeWidthStr;

use crate::{
    SimpleSong,
    library::SongInfo,
    theme::{DisplayTheme, fade_out},
    tui::widgets::popup::{FRAME_X, popup_frame},
    ui_state::UiState,
};

const WIDTH: u16 = 60;
const COLUMNS_HEIGHT: u16 = 6;
const NUMBERS: usize = 6;

pub struct UserStats;
impl StatefulWidget for UserStats {
    type State = UiState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let theme = state.theme.get_display_theme(true);
        let stats = state.stats.get_lib_stats();
        let most_played = state.stats.get_most_played();

        let width = WIDTH.min(area.width.saturating_sub(FRAME_X * 2 + 2));
        let mut below = vec![
            Line::default(),
            Line::from_iter([
                format_duration(stats.total_duration).fg(theme.accent),
                " of music".fg(theme.text_muted_lit),
            ])
            .centered(),
        ];
        if !most_played.is_empty() {
            below.push(Line::default());
            below.extend(heading("Most played", theme, width));
            below.extend(
                most_played
                    .iter()
                    .map(|s| song_line(s, theme, width as usize)),
            );
        }

        let hints = [("any key", "close")];
        let size = (width, COLUMNS_HEIGHT + below.len() as u16);
        let inner = popup_frame(area, buf, theme, "Library Stats", &hints, size);
        let [columns, rest] = inner.layout(&Layout::vertical([
            Constraint::Length(COLUMNS_HEIGHT),
            Constraint::Fill(1),
        ]));
        let [left, right] =
            columns.layout(&Layout::horizontal([Constraint::Fill(1); 2]).spacing(4));

        let mut library = heading("Library", theme, left.width);
        library.extend([
            stat_line(print_commas(stats.total_tracks), "tracks", theme),
            stat_line(print_commas(stats.total_artists), "artists", theme),
            stat_line(print_commas(stats.total_albums), "albums", theme),
            stat_line(print_commas(stats.total_playlists), "playlists", theme),
        ]);
        let mut listening = heading("Listening", theme, right.width);
        listening.extend([
            stat_line(print_commas(stats.total_plays), "plays", theme),
            stat_line(print_commas(stats.unique_plays), "songs played", theme),
            stat_line(
                format!("{:.1}%", stats.play_percentage),
                "of your library",
                theme,
            ),
        ]);

        Paragraph::new(library).render(left, buf);
        Paragraph::new(listening).render(right, buf);
        Paragraph::new(below).render(rest, buf);
    }
}

fn heading(name: &'static str, theme: &DisplayTheme, width: u16) -> Vec<Line<'static>> {
    vec![
        Line::from(name).fg(theme.text_primary).bold(),
        Line::from("─".repeat(width as usize)).fg(theme.text_muted),
    ]
}

fn stat_line(value: String, label: &'static str, theme: &DisplayTheme) -> Line<'static> {
    Line::from_iter([
        format!("{value:>NUMBERS$}  ").fg(theme.text_primary),
        label.fg(theme.text_muted_lit),
    ])
}

fn song_line(
    (song, plays): &(Arc<SimpleSong>, u16),
    theme: &DisplayTheme,
    width: usize,
) -> Line<'static> {
    let room = width.saturating_sub(NUMBERS + 4);
    let artist_room = song.get_artist().width().min(room * 2 / 5);
    let title_room = room - artist_room;
    let name =
        |name: &str, color, room| fade_out(name.to_string().fg(color), room, theme.bg, theme.dark);

    let title = name(song.get_title(), theme.text_primary, title_room);
    let gap = title_room.saturating_sub(song.get_title().width()) + 2;
    let mut line = Line::from(format!("{plays:>NUMBERS$}  ").fg(theme.accent));
    line.extend(title);
    line.push_span(" ".repeat(gap));
    line.extend(name(song.get_artist(), theme.text_muted_lit, artist_room));
    line
}

fn print_commas(i: u32) -> String {
    if i < 999 {
        return format!("{i}");
    }

    i.to_string()
        .as_bytes()
        .rchunks(3)
        .rev()
        .map(std::str::from_utf8)
        .collect::<Result<Vec<&str>, _>>()
        .unwrap()
        .join(",")
}

fn format_duration(total_seconds: f32) -> String {
    let total_secs = total_seconds as u64;
    let days = total_secs / 86400;
    let hours = (total_secs % 86400) / 3600;
    let minutes = (total_secs % 3600) / 60;

    match (days, hours, minutes) {
        (0, 0, m) => format!("{}m", m),
        (0, h, m) => format!("{}h {}m", h, m),
        (d, h, m) => format!("{}d {}h {}m", d, h, m),
    }
}
