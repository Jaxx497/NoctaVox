use crate::{
    DurationStyle, SimpleSong,
    library::{Album, SongInfo},
    theme::{
        DisplayTheme, ThemeIcons, fade_color, fade_out, fade_out_spans, interpolate_color,
        push_char,
    },
    tui::widgets::tracklist::{
        TRAD_ROW_HEIGHT, TRAD_ROW_MARGIN, column_widths, search_columns, status_width,
        trad_right_width,
    },
    ui_state::{LayoutStyle, MatchSpans, Mode, Pane, UiState},
};
use ratatui::{
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Cell, Row},
};
use std::sync::Arc;
use unicode_width::UnicodeWidthStr;

const SEARCH_DIM: f32 = 0.7;

pub struct RowPalette {
    pub primary: Color,
    pub secondary: Color,
    pub artist: Color,
    pub accent: Color,
    pub muted: Color,
    pub hit: Color,
    pub search_title: Color,
    pub search_meta: Color,
    pub title_mod: Modifier,
}

impl RowPalette {
    pub fn base(t: &DisplayTheme) -> Self {
        RowPalette {
            primary: t.text_primary,
            secondary: fade_color(t.dark, t.text_secondary, 0.8),
            artist: t.text_quiet(),
            accent: fade_color(t.dark, t.accent, 0.8),
            muted: t.text_muted,
            hit: t.accent,
            search_title: fade_color(t.dark, t.text_primary, SEARCH_DIM),
            search_meta: fade_color(t.dark, t.text_secondary, SEARCH_DIM),
            title_mod: Modifier::empty(),
        }
    }

    pub fn marked(t: &DisplayTheme) -> Self {
        RowPalette {
            primary: t.marked(),
            search_title: t.marked(),
            ..Self::base(t)
        }
    }

    pub fn missing(grey: Color, hit: Color) -> Self {
        RowPalette {
            primary: grey,
            secondary: grey,
            artist: grey,
            accent: grey,
            muted: grey,
            hit,
            search_title: grey,
            search_meta: grey,
            title_mod: Modifier::empty(),
        }
    }

    /// The row's own colors at full strength, with a bold title.
    pub fn cursor(t: &DisplayTheme, primary: Color) -> Self {
        RowPalette {
            primary,
            secondary: t.text_secondary,
            artist: t.text_secondary,
            accent: t.accent,
            muted: t.text_muted_lit,
            hit: t.accent,
            search_title: primary,
            search_meta: t.text_secondary,
            title_mod: Modifier::BOLD,
        }
    }
}

pub struct RowCtx<'a> {
    pub state: &'a UiState,
    pub theme: &'a DisplayTheme,
    pub selected_album: Option<&'a Album>,
    pub mode: Mode,
    pub layout: &'a LayoutStyle,
    pub icons: &'a ThemeIcons,
    pub palette_base: RowPalette,
    pub palette_selected: RowPalette,
    pub palette_missing: RowPalette,
    pub missing_icon: Color,
    pub width: u16,
    pub columns: Vec<u16>,
}

impl<'a> RowCtx<'a> {
    pub fn new(state: &'a UiState, width: u16) -> Self {
        let mode = state.get_mode().clone();
        let focus = matches!(state.get_pane(), Pane::TrackList | Pane::Search);
        let theme = state.theme.get_display_theme(focus);
        let red = match theme.bg_error {
            Color::Reset => Color::Red,
            red => red,
        };

        RowCtx {
            state,
            theme,
            mode,
            selected_album: state.get_selected_album(),
            layout: &state.layout,
            icons: state.theme.icons(),
            palette_base: RowPalette::base(theme),
            palette_selected: RowPalette::marked(theme),
            palette_missing: RowPalette::missing(theme.text_muted, theme.accent),
            missing_icon: match focus {
                true => red,
                false => interpolate_color(theme.bg, red, 0.5),
            },
            width,
            columns: column_widths(state, width),
        }
    }

    /// Long names fade out at the edge of their column.
    fn name(
        &self,
        name: &str,
        color: Color,
        modifier: Modifier,
        room: usize,
    ) -> Vec<Span<'static>> {
        let name = Span::raw(name.to_string()).fg(color).add_modifier(modifier);
        fade_out(name, room, self.bg(), self.theme.dark)
    }

    fn is_missing(&self, song: &SimpleSong) -> bool {
        self.state.library().unreachable.contains(&song.id)
    }

    fn bg(&self) -> Color {
        match self.layout {
            LayoutStyle::Traditional => self.theme.bg,
            LayoutStyle::Minimal => self.theme.bg_global,
        }
    }

    fn room(&self, column: usize) -> usize {
        self.columns.get(column).copied().unwrap_or(0) as usize
    }
}

pub struct CellFactory;

impl CellFactory {
    pub fn trad_cell_gutter(
        ctx: &RowCtx,
        song: &Arc<SimpleSong>,
        idx: usize,
        p: &RowPalette,
    ) -> Cell<'static> {
        let number =
            CellFactory::track_disc_super(ctx.layout, song, idx, ctx.selected_album.is_some());
        Cell::from(Line::from(number).fg(p.accent).right_aligned())
    }

    pub fn trad_cell_main(ctx: &RowCtx, song: &Arc<SimpleSong>, p: &RowPalette) -> Cell<'static> {
        let room = ctx.room(1);
        let label = song.filetype.as_str_label();
        let title_room = room.saturating_sub(label.width() + 1);

        let mut title = ctx.name(song.get_title(), p.primary, p.title_mod, title_room);
        title.push(Span::raw(" "));
        title.push(Span::raw(label).fg(p.muted));
        let artist = ctx.name(song.get_artist(), p.artist, Modifier::empty(), room);

        Cell::from(Text::from(vec![Line::from(title), Line::from(artist)]))
    }

    pub fn trad_cell_duration(
        ctx: &RowCtx,
        s: &Arc<SimpleSong>,
        style: DurationStyle,
        p: &RowPalette,
    ) -> Cell<'static> {
        let duration = s.get_duration_str(style);
        let mut line = Line::default();
        if let Some(icon) = CellFactory::status_icon(ctx, s) {
            let color = icon.style.fg.unwrap_or(p.accent);
            line.push_span(icon.fg(color));
            let playing = ctx
                .state
                .get_now_playing()
                .is_some_and(|now| now.id == s.id);
            let number = match ctx.state.playback.queue_position(s.id) {
                Some(n) if !playing => format!(" {n}"),
                _ => String::new(),
            };
            if line.width() + number.width() <= status_width(ctx.width) as usize {
                line.push_span(number.fg(p.muted));
            }
        }

        // The icons line up however long the time is.
        let gap =
            (trad_right_width(ctx.width) as usize).saturating_sub(line.width() + duration.width());
        line.push_span(" ".repeat(gap));
        line.push_span(duration.fg(p.muted));
        Cell::from(line.right_aligned())
    }

    pub fn status_icon(ctx: &RowCtx, song: &Arc<SimpleSong>) -> Option<Span<'static>> {
        let is_playing = ctx.state.get_now_playing().as_ref().map(|s| s.id) == Some(song.id);
        let is_queued = ctx.state.playback.is_queued(song.id);

        if is_playing {
            Some(ctx.icons.playing.to_string().into())
        } else if ctx.is_missing(song) {
            Some(ctx.icons.missing.to_string().fg(ctx.missing_icon))
        } else if is_queued && !matches!(ctx.mode, Mode::Queue) {
            Some(ctx.icons.queued.to_string().into())
        } else {
            None
        }
    }

    pub fn status_cell(ctx: &RowCtx, song: &Arc<SimpleSong>) -> Cell<'static> {
        Cell::from(Self::status_icon(ctx, song).unwrap_or_else(|| "".into()))
    }

    pub fn duration_cell(s: &Arc<SimpleSong>, style: DurationStyle) -> Cell<'static> {
        let duration_str = s.get_duration_str(style);
        Cell::from(Text::from(duration_str).right_aligned())
    }

    pub fn track_disc_super(
        layout: &LayoutStyle,
        song: &Arc<SimpleSong>,
        idx: usize,
        has_album: bool,
    ) -> String {
        let track = match (has_album, song.track_no) {
            (true, Some(t)) => t,
            _ => (idx + 1) as u32,
        };

        match (has_album, song.disc_no, layout) {
            (true, Some(d), LayoutStyle::Traditional) => {
                format!("ᴰ{}⁻{}", superscript(d, 1), superscript(track, 2))
            }
            _ => superscript(track, 2),
        }
    }
}

const SUPERSCRIPT: [&str; 10] = ["⁰", "¹", "²", "³", "⁴", "⁵", "⁶", "⁷", "⁸", "⁹"];
fn superscript(n: u32, width: usize) -> String {
    format!("{n:0width$}")
        .chars()
        .map(|c| SUPERSCRIPT[c.to_digit(10).unwrap() as usize])
        .collect()
}

pub(crate) fn build_row(ctx: &RowCtx, song: &Arc<SimpleSong>, idx: usize) -> Row<'static> {
    let ms = ctx.state.get_multi_select_indices().contains(&idx);
    let missing = !ms && ctx.is_missing(song);
    let p = if ms {
        &ctx.palette_selected
    } else if missing {
        &ctx.palette_missing
    } else {
        &ctx.palette_base
    };
    let selected = ctx.state.nav.table_pos.selected() == Some(idx);
    let cursor = selected && matches!(ctx.state.get_pane(), Pane::TrackList);
    let p = match cursor {
        true if missing => &RowPalette {
            title_mod: Modifier::BOLD,
            ..RowPalette::missing(ctx.theme.text_muted_lit, ctx.theme.accent)
        },
        true => &RowPalette::cursor(ctx.theme, p.primary),
        false => p,
    };
    match (&ctx.mode, ctx.layout) {
        (Mode::Search, LayoutStyle::Traditional) => trad_result(ctx, song, p),
        (Mode::Search, LayoutStyle::Minimal) => minimal_result(ctx, song, p, selected, cursor),
        (Mode::Power, _) => power(ctx, song, p),
        (Mode::Library | Mode::Queue, LayoutStyle::Traditional) => {
            standard_tracklist(ctx, song, idx, p)
        }
        (Mode::Library | Mode::Queue, LayoutStyle::Minimal) => minimal_tracklist(ctx, song, idx, p),
        _ => Row::default(),
    }
}

fn standard_tracklist(
    ctx: &RowCtx,
    s: &Arc<SimpleSong>,
    idx: usize,
    p: &RowPalette,
) -> Row<'static> {
    let index = CellFactory::trad_cell_gutter(ctx, s, idx, p);
    let left = CellFactory::trad_cell_main(ctx, s, p);
    let right = CellFactory::trad_cell_duration(ctx, s, DurationStyle::Clean, p);

    Row::new([index, left, right])
        .height(TRAD_ROW_HEIGHT)
        .bottom_margin(TRAD_ROW_MARGIN)
}

fn minimal_tracklist(
    ctx: &RowCtx,
    s: &Arc<SimpleSong>,
    idx: usize,
    p: &RowPalette,
) -> Row<'static> {
    let idx = Cell::from(
        Line::from(
            CellFactory::track_disc_super(ctx.layout, s, idx, ctx.selected_album.is_some()) + " ",
        )
        .right_aligned(),
    )
    .fg(p.accent);
    let symbol = CellFactory::status_cell(ctx, s).fg(p.secondary);
    let title = ctx.name(s.get_title(), p.primary, p.title_mod, ctx.room(1));
    let title = Cell::from(Line::from(title));
    let duration = CellFactory::duration_cell(s, DurationStyle::Clean).fg(p.muted);

    Row::new([idx, title, symbol, duration])
}

fn power(ctx: &RowCtx, s: &Arc<SimpleSong>, p: &RowPalette) -> Row<'static> {
    let column = |i, name: &str, color, modifier| {
        Cell::from(Line::from(ctx.name(name, color, modifier, ctx.room(i))))
    };
    let title_col = column(0, s.get_title(), p.search_title, p.title_mod);
    let artist_col = column(1, s.get_artist(), p.search_meta, Modifier::empty());
    let album_col = column(2, s.get_album(), p.search_meta, Modifier::empty());

    match ctx.layout {
        LayoutStyle::Traditional => {
            let symbol = CellFactory::status_cell(ctx, s);
            let dur_col = CellFactory::duration_cell(s, DurationStyle::Clean).fg(p.muted);
            Row::new([title_col, artist_col, album_col, symbol, dur_col])
        }
        LayoutStyle::Minimal => Row::new([title_col, artist_col, album_col]),
    }
}

fn trad_result(ctx: &RowCtx, s: &Arc<SimpleSong>, p: &RowPalette) -> Row<'static> {
    let hits = Hits::new(ctx, s, p);
    let room = ctx.width.saturating_sub(trad_right_width(ctx.width) + 2) as usize;

    let (artist, album) = (s.get_artist(), s.get_album());
    let album_color = match ctx.is_missing(s) {
        true => p.artist,
        false => ctx.theme.text_muted_lit,
    };
    let mut details = Vec::new();
    if album.is_empty() {
        details.extend(hits.spans(artist, |m| &m.artist, p.artist, room));
    } else {
        let artist_room = room.saturating_sub(album.width() + 3).max(room / 2);
        let album_room = room.saturating_sub(artist.width().min(artist_room) + 3);
        details.extend(hits.spans(artist, |m| &m.artist, p.artist, artist_room));
        details.push(" · ".fg(ctx.theme.text_muted));
        details.extend(hits.spans(album, |m| &m.album, album_color, album_room));
    }

    let title = Line::from(hits.spans(s.get_title(), |m| &m.title, p.primary, room))
        .add_modifier(p.title_mod);
    let main = Cell::from(Text::from(vec![title, Line::from(details)]));
    let right = CellFactory::trad_cell_duration(ctx, s, DurationStyle::Clean, p);

    Row::new([main, right])
        .height(TRAD_ROW_HEIGHT)
        .bottom_margin(TRAD_ROW_MARGIN)
}

fn minimal_result(
    ctx: &RowCtx,
    s: &Arc<SimpleSong>,
    p: &RowPalette,
    selected: bool,
    cursor: bool,
) -> Row<'static> {
    let hits = Hits::new(ctx, s, p);
    let [title_room, artist_room] = search_columns(ctx.width).map(usize::from);
    let grey = match ctx.is_missing(s) {
        true => p.artist,
        false => ctx.theme.text_muted_lit,
    };
    let artist = if cursor { p.artist } else { grey };

    let mut title = vec![
        Line::from(hits.spans(s.get_title(), |m| &m.title, p.primary, title_room))
            .add_modifier(p.title_mod),
    ];
    if selected {
        let mut album = vec![Span::raw("  ")];
        let room = title_room.saturating_sub(2);
        album.extend(hits.spans(s.get_album(), |m| &m.album, grey, room));
        title.push(Line::from(album));
    }

    Row::new([
        Cell::from(Text::from(title)),
        Cell::from(Line::from(hits.spans(
            s.get_artist(),
            |m| &m.artist,
            artist,
            artist_room,
        ))),
        CellFactory::duration_cell(s, DurationStyle::Clean).fg(p.muted),
    ])
    .height(1 + selected as u16)
}

/// Accents are too weak to mark matches on light themes, so the rest fades instead.
struct Hits<'a> {
    matches: Option<&'a MatchSpans>,
    color: Color,
    rest: Option<Color>,
    bold: bool,
    bg: Color,
    dark: bool,
}

impl<'a> Hits<'a> {
    fn new(ctx: &'a RowCtx, s: &SimpleSong, p: &RowPalette) -> Self {
        let (color, rest) = match ctx.theme.dark {
            true => (p.hit, None),
            false => (p.primary, Some(ctx.theme.text_faded())),
        };
        Hits {
            matches: ctx.state.get_match_spans(s.id),
            color,
            rest,
            // A blank accent or background can't be told apart by color.
            bold: !matches!(rest.unwrap_or(color), Color::Rgb(..)),
            bg: ctx.bg(),
            dark: ctx.theme.dark,
        }
    }

    fn spans(
        &self,
        text: &str,
        field: fn(&MatchSpans) -> &Vec<u32>,
        base: Color,
        room: usize,
    ) -> Vec<Span<'static>> {
        let hits = self.matches.map_or(&[][..], |m| field(m).as_slice());
        let base = self.rest.unwrap_or(base);

        let mut spans = Vec::new();
        for (i, c) in text.chars().enumerate() {
            let style = match hits.binary_search(&(i as u32)) {
                Ok(_) if self.bold => Style::new().fg(self.color).bold(),
                Ok(_) => Style::new().fg(self.color),
                Err(_) => Style::new().fg(base),
            };
            push_char(&mut spans, c, style);
        }
        fade_out_spans(spans, room, self.bg, self.dark)
    }
}
