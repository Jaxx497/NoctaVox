use crate::{
    theme::{Bar, animation_time, fade_area, fade_edges, paint_cursor},
    tui::widgets::{
        empty_message,
        tracklist::{
            TRAD_ROW_HEIGHT, TRAD_ROW_STRIDE, create_standard_table, create_table_block,
            has_header, numbers_on_edge,
            row::{RowCtx, build_row},
            scroll_offset, title_lines,
        },
    },
    ui_state::{LayoutStyle, Mode, Pane, Root, RowKind, UiState},
};
use ratatui::{
    buffer::Buffer,
    layout::{Margin, Rect},
    text::Line,
    widgets::{Row, StatefulWidget, TableState, Widget},
};

const TRAD_FADE: f32 = 0.6;
const TRAD_FADE_SONGS: usize = 7;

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
        let block = create_table_block(state, theme, area);
        let rows_area = block.inner(area);
        let searching = *state.get_mode() == Mode::Search;
        let header = has_header(state, area).then(|| {
            let room = Rect {
                y: area.y + 2,
                height: 2,
                ..area.inner(Margin::new(4, 0))
            };
            (room, title_lines(state, theme, room.width))
        });

        if songs.is_empty() {
            block.render(area, buf);
            draw_header(header, buf);
            let (message, hint) = empty_text(state);
            return empty_message(rows_area, buf, theme, &message, hint);
        }

        let ctx = RowCtx::new(state, rows_area.width);

        let total = songs.len();
        let tracklist = !matches!(&ctx.mode, Mode::Power);
        let trad_rows = tracklist && matches!(ctx.layout, LayoutStyle::Traditional);
        let open = (searching && !trad_rows) as u16;
        let (row_height, bar_height) = match trad_rows {
            true => (TRAD_ROW_STRIDE, TRAD_ROW_HEIGHT),
            false => (1, 1),
        };

        let capacity = rows_area
            .height
            .saturating_sub(open)
            .max(1)
            .div_ceil(row_height) as usize;
        let sel = state.nav.table_pos.selected().unwrap_or(0);
        let offset = scroll_offset(total, capacity, sel, state.nav.table_pos.offset());
        let end = (offset + capacity).min(total);

        let rows: Vec<Row> = songs[offset..end]
            .iter()
            .enumerate()
            .map(|(i, song)| build_row(&ctx, song, i + offset))
            .collect();

        let table = create_standard_table(rows, state, theme, block, rows_area.width);
        state.nav.table_pos.select(Some(sel));
        *state.nav.table_pos.offset_mut() = offset;
        let mut local = TableState::default().with_selected(Some(sel.saturating_sub(offset)));
        StatefulWidget::render(table, area, buf, &mut local);
        // The table scrolls further when the selected row doesn't fully fit.
        let offset = offset + local.offset();

        draw_header(header, buf);

        let on_list = matches!(state.get_pane(), Pane::TrackList);
        let minimal = state.layout == LayoutStyle::Minimal;
        let bg = if minimal { theme.bg_global } else { theme.bg };
        let gap = match (theme.has_borders(), minimal) {
            (true, _) => 2,
            (false, true) => 0,
            (false, false) => 1,
        };
        let bar = area.inner(Margin::new(gap, 0));

        let ink = (total - offset) * row_height as usize - (row_height - bar_height) as usize;
        let above = offset > 0;
        let below = ink + open as usize > rows_area.height as usize;
        if !trad_rows {
            fade_edges(buf, rows_area, bg, above, below);
        } else if end - offset >= TRAD_FADE_SONGS {
            // Tall rows fade a whole song at a time.
            let last = (end - offset - 1) as u16 * row_height;
            for (_, y) in [(above, 0), (below, last)]
                .into_iter()
                .filter(|(on, _)| *on)
            {
                let song = Rect {
                    y: rows_area.y + y,
                    height: bar_height,
                    ..rows_area
                };
                fade_area(buf, song.intersection(rows_area), bg, TRAD_FADE);
            }
        }

        let typing = matches!(state.get_pane(), Pane::Search);
        for &i in state.get_multi_select_indices() {
            if !(offset..end).contains(&i) || (on_list && i == sel) {
                continue; // off screen, or the cursor's own row
            }
            let below_open = if i > sel { open } else { 0 };
            let y = rows_area.y + (i - offset) as u16 * row_height + below_open;
            let height = bar_height.min(rows_area.bottom().saturating_sub(y));
            Bar::SELECTION.paint(buf, Rect { y, height, ..bar }, theme.marked_bg(), bg, None);
        }

        if tracklist && (on_list || typing) {
            let above = sel.saturating_sub(offset) as u16;
            let top = rows_area.y + above * row_height;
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

fn draw_header(header: Option<(Rect, [Line; 2])>, buf: &mut Buffer) {
    let Some((room, lines)) = header else { return };
    for (line, row) in lines.into_iter().zip(room.rows()) {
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
