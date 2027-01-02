use crate::{
    DurationStyle, get_readable_duration,
    library::SongInfo,
    theme::{
        Bar, DisplayTheme, animation_time, fade_area, fade_edges, fade_into, fade_out, paint_cursor,
    },
    tui::widgets::{
        empty_message, surface,
        tracklist::{
            COLUMN_SPACING, TRAD_ROW_HEIGHT, TRAD_ROW_STRIDE, all_playlists, badge,
            create_standard_table, create_table_block, has_header, header_lines, numbers_on_edge,
            row::{RowCtx, build_row, superscript},
            scroll_offset, section_margin, section_starts,
        },
    },
    ui::{LayoutStyle, Mode, Pane, Root, RowKind, UiState},
};
use ratatui::{
    buffer::Buffer,
    layout::{Margin, Rect},
    style::Stylize,
    text::Line,
    widgets::{Row, StatefulWidget, TableState, Widget},
};
use std::ops::Range;
use unicode_width::UnicodeWidthStr;

const TRAD_FADE: f32 = 0.6;
const SECTION_RULE: f32 = 0.35;
const HEADING_RULE_MIN: usize = 6; // the line and spaces next to a long title

pub struct SongTable;
impl StatefulWidget for SongTable {
    type State = UiState;
    fn render(
        self,
        area: ratatui::prelude::Rect,
        buf: &mut ratatui::prelude::Buffer,
        state: &mut Self::State,
    ) {
        let focus = matches!(state.get_pane(), Pane::TrackList | Pane::Search);
        let theme = state.theme.get_display_theme(focus);
        let songs = state.get_legal_songs();
        let searching = *state.get_mode() == Mode::Search;
        let header_area = Rect {
            y: area.y + 2,
            height: area.height.saturating_sub(2),
            ..area.inner(Margin::new(4, 0))
        };
        let header = match has_header(state) {
            true => header_lines(state, theme, header_area.width, area.height),
            false => Vec::new(),
        };
        let block = create_table_block(state, theme, area, header.len());
        let rows_area = block.inner(area);

        if songs.is_empty() {
            block.render(area, buf);
            draw_header(header, header_area, buf);
            let (message, hint) = empty_text(state);
            return empty_message(rows_area, buf, theme, &message, hint);
        }

        let ctx = RowCtx::new(state, rows_area.width);

        let total = songs.len();
        let tracklist = !matches!(&ctx.mode, Mode::Power);
        let trad_rows = tracklist && !state.single_line_rows();
        let open = (searching && !trad_rows) as u16;
        let (row_height, bar_height) = match trad_rows {
            true => (TRAD_ROW_STRIDE, TRAD_ROW_HEIGHT),
            false => (1, 1),
        };

        let sections = section_starts(state);
        let margin = |i: usize| match sections.contains(&i) {
            true => section_margin(state, i),
            false => 0,
        };
        let room = rows_area.height.saturating_sub(open).max(1);
        let sel = state.nav.table_pos.selected().unwrap_or(0);
        let offset = scroll_offset(
            total,
            room,
            sel,
            state.nav.table_pos.offset(),
            row_height - bar_height,
            |i| margin(i) + row_height,
        );

        // The line each song on screen starts on, with and without its heading.
        let mut spots = Vec::new();
        let mut next = 0;
        for i in offset..total {
            if next >= rows_area.height {
                break;
            }
            let lead = match i == offset && !trad_rows {
                true => margin(i).min(1),
                false => margin(i),
            };
            spots.push((next, next + lead));
            next += lead + row_height + if i == sel { open } else { 0 };
        }
        let end = offset + spots.len();

        let rows: Vec<Row> = songs[offset..end]
            .iter()
            .enumerate()
            .zip(&spots)
            .filter(|(_, (_, top))| *top < rows_area.height)
            .map(|((i, song), (start, top))| {
                build_row(&ctx, song, i + offset).top_margin(top - start)
            })
            .collect();
        let table = create_standard_table(rows, state, theme, block, &ctx.columns);
        let title_x = ctx.columns.first().map_or(0, |w| w + COLUMN_SPACING);
        state.nav.table_pos.select(Some(sel));
        *state.nav.table_pos.offset_mut() = offset;
        let mut local = TableState::default().with_selected(Some(sel.saturating_sub(offset)));
        StatefulWidget::render(table, area, buf, &mut local);
        // The table scrolls further when the selected row doesn't fully fit.
        let skipped = spots.get(local.offset()).map_or(0, |(start, _)| *start);
        spots.drain(..local.offset().min(spots.len()));
        for (start, top) in &mut spots {
            (*start, *top) = (*start - skipped, *top - skipped);
        }
        let offset = offset + local.offset();

        draw_header(header, header_area, buf);

        let on_list = matches!(state.get_pane(), Pane::TrackList);
        let bg = surface(state, theme);
        let gap = match (theme.has_borders(), &state.layout) {
            (true, _) => 2,
            (false, LayoutStyle::Minimal) => 0,
            (false, LayoutStyle::Traditional) => 1,
        };
        let bar = area.inner(Margin::new(gap, 0));

        // The space at the end of a heading's badge hangs over, so its time lines up with the rows.
        let list = Rect {
            width: rows_area.width + 1,
            ..rows_area
        }
        .intersection(area);
        let (indent, lift) = match trad_rows {
            true => (0, 2),
            false => (title_x, 1),
        };
        for (n, &i) in sections.iter().enumerate() {
            let Some((_, top)) = i.checked_sub(offset).and_then(|i| spots.get(i)) else {
                continue;
            };
            let line = Rect {
                x: rows_area.x + indent,
                y: rows_area.y + top.saturating_sub(lift),
                width: list.width.saturating_sub(indent),
                height: 1,
            };
            let section = i..sections.get(n + 1).copied().unwrap_or(total);
            section_heading(
                state,
                theme,
                section,
                rows_area.width.saturating_sub(indent),
            )
            .render(line.intersection(list), buf);
        }

        let above = offset > 0;
        let below = end < total || next - skipped - (row_height - bar_height) > rows_area.height;
        if !trad_rows {
            fade_edges(buf, list, bg, above, below);
        } else {
            // Tall rows fade a whole song at a time.
            let ends = [(above, spots.first()), (below, spots.last())];
            for (start, top) in ends.iter().filter(|(on, _)| *on).filter_map(|(_, s)| *s) {
                let song = Rect {
                    y: rows_area.y + start,
                    height: top - start + bar_height,
                    ..list
                };
                fade_area(buf, song.intersection(list), bg, TRAD_FADE);
            }
        }

        let typing = matches!(state.get_pane(), Pane::Search);
        for &i in state.get_multi_select_indices() {
            let Some((_, top)) = i.checked_sub(offset).and_then(|i| spots.get(i)) else {
                continue;
            };
            if on_list && i == sel {
                continue; // the cursor's own row
            }
            let y = rows_area.y + top;
            let height = bar_height.min(rows_area.bottom().saturating_sub(y));
            Bar::SELECTION.paint(buf, Rect { y, height, ..bar }, theme.marked_bg(), bg, None);
        }

        if tracklist && (on_list || typing) {
            let top = spots.get(sel.saturating_sub(offset)).map_or(0, |s| s.1);
            let top = rows_area.y + top;
            let height = (top + bar_height + open)
                .min(rows_area.bottom())
                .saturating_sub(top);
            let bar = Rect {
                y: top,
                height,
                ..bar
            };
            if typing {
                return Bar::SELECTION.paint(buf, bar, theme.cursor_preview_bg(), bg, None);
            }

            let from = match cursor_on_marked(state) {
                true => theme.cursor_on_marked_bg(),
                false => theme.cursor_bg(),
            };
            match numbers_on_edge(state, theme) {
                true => Bar::SELECTION.paint(buf, bar, from, bg, Some(animation_time())),
                false => paint_cursor(buf, bar, from, bg, theme.accent, true),
            }
        }
    }
}

fn section_heading(
    state: &UiState,
    theme: &DisplayTheme,
    section: Range<usize>,
    width: u16,
) -> Line<'static> {
    let songs = state.get_legal_songs();
    let song = &songs[section.start];
    let single_line = state.single_line_rows();
    let bg = surface(state, theme);
    let width = width as usize;
    let disc = song.disc();

    let mut tag = Line::default();
    if state.get_selected_album().is_none() && state.layout == LayoutStyle::Traditional {
        let length = songs[section.clone()]
            .iter()
            .map(|s| s.get_duration())
            .sum();
        let length = get_readable_duration(length, DurationStyle::Clean);
        tag = Line::from(vec![" ".into(), badge(&length, theme)]);
    }
    let rule_end = (width + 1).saturating_sub(tag.width()).min(width);

    let mut line = if state.get_selected_album().is_some() {
        if single_line {
            return Line::from(format!("ᴰⁱˢᶜ {}", superscript(disc, 1)).fg(theme.text_muted));
        }
        Line::from(format!("Disc {disc}").fg(theme.text_muted))
    } else if all_playlists(state) {
        let mut playlists = state.playlists.values();
        let mut next = 0;
        let playlist = playlists.find(|p| {
            next += p.len();
            next > section.start
        });
        let name = playlist.map_or(String::new(), |p| p.name.clone());
        let room = rule_end.saturating_sub(HEADING_RULE_MIN);
        Line::from(fade_out(
            name.fg(theme.text_muted_lit),
            room,
            bg,
            theme.dark,
        ))
    } else {
        let Some(album) = state.library().albums.get(&song.album_id) else {
            return Line::default();
        };
        let mut details = album
            .known_year()
            .map_or(String::new(), |y| format!(" ({y})"));
        if album.tracklist.iter().any(|s| s.disc() != disc) {
            details += &format!(" {} Disc {disc}", state.theme.icons().decorator);
        }
        let room = rule_end.saturating_sub(details.width() + HEADING_RULE_MIN);
        let title = album.display_title().to_string().fg(theme.text_muted_lit);
        let mut line = Line::from(fade_out(title, room, bg, theme.dark));
        line.push_span(details.fg(theme.text_muted));
        line
    };

    // Tall rows have it centered on the line, unless the badge is in the way.
    // Single-line rows have it on the left.
    let before = match single_line {
        true => 0,
        false => (width.saturating_sub(line.width() + 2) / 2)
            .min(rule_end.saturating_sub(line.width() + 3)),
    };
    let after = rule_end.saturating_sub(line.width() + before + 1 + !single_line as usize);
    let faint = fade_into(bg, theme.dark, theme.text_muted, SECTION_RULE);
    if before > 0 {
        line.spans
            .insert(0, format!("{} ", "─".repeat(before)).fg(faint));
    }
    line.push_span(format!(" {}", "─".repeat(after)).fg(faint));
    line.extend(tag);
    line
}

fn draw_header(lines: Vec<Line>, area: Rect, buf: &mut Buffer) {
    for (line, row) in lines.into_iter().zip(area.rows()) {
        line.centered().render(row, buf);
    }
}

fn empty_text(state: &UiState) -> (String, &'static str) {
    let (message, hint) = match state.selected_row().map(|r| &r.kind) {
        _ if *state.get_mode() == Mode::Search => match state.search.is_ready() {
            true => return (format!("No songs match “{}”", state.search.get()), ""),
            false => ("Search your library", "title, artist or album"),
        },
        _ if state.library().songs.is_empty() => match state.get_roots().is_empty() {
            true => ("No music folders yet", "press ` to add one"),
            false => ("No songs found", "press f5 to rescan your folders"),
        },
        Some(RowKind::Playlist(_)) => ("This playlist is empty", "press a on a song to add it"),
        Some(RowKind::Category(Root::Playlist)) => match state.playlists.is_empty() {
            true => ("No playlists yet", "press c to create one"),
            false => ("Your playlists are empty", "press a on a song to add it"),
        },
        _ => ("No songs here", ""),
    };
    (message.to_string(), hint)
}

pub(super) fn cursor_on_marked(state: &UiState) -> bool {
    state
        .nav
        .table_pos
        .selected()
        .is_some_and(|i| state.get_multi_select_indices().contains(&i))
}
