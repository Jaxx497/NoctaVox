use crate::{
    theme::{Bar, DisplayTheme, fade_edges, paint_cursor, paint_rail},
    tui::widgets::tracklist::{
        TRAD_ROW_HEIGHT, TRAD_ROW_STRIDE, create_empty_block, create_standard_table,
        create_table_block, has_header,
        row::{RowCtx, build_row},
        scroll_offset, title_lines,
    },
    ui_state::{LayoutStyle, Mode, Pane, UiState},
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Margin, Rect},
    style::Stylize,
    text::{Line, Text},
    widgets::{Row, StatefulWidget, TableState, Widget},
};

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
        if songs.is_empty() && matches!(state.get_mode(), Mode::Library | Mode::Queue) {
            return Widget::render(create_empty_block(theme, ""), area, buf);
        }

        let block = create_table_block(state, theme, area);
        let rows_area = block.inner(area);
        let searching = *state.get_mode() == Mode::Search;
        if songs.is_empty() && searching {
            block.render(area, buf);
            return empty_search(rows_area, buf, state, theme);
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

        let header = has_header(state, area).then(|| {
            let room = Rect {
                y: area.y + 2,
                height: 2,
                ..area.inner(Margin::new(4, 0))
            };
            (room, title_lines(state, theme, room.width))
        });

        let table = create_standard_table(rows, state, theme, block, rows_area.width);
        state.nav.table_pos.select(Some(sel));
        *state.nav.table_pos.offset_mut() = offset;
        let mut local = TableState::default().with_selected(Some(sel.saturating_sub(offset)));
        StatefulWidget::render(table, area, buf, &mut local);
        // The table scrolls further when the selected row doesn't fully fit.
        let offset = offset + local.offset();

        if let Some((room, lines)) = header {
            for (line, row) in lines.into_iter().zip(room.rows()) {
                line.centered().render(row, buf);
            }
        }

        let on_list = matches!(state.get_pane(), Pane::TrackList);
        let minimal = state.layout == LayoutStyle::Minimal;
        let bg = if minimal { theme.bg_global } else { theme.bg };
        let gap = match (theme.has_borders(), minimal) {
            (true, _) => 2,
            (false, true) => 0,
            (false, false) => 1,
        };
        let bar = area.inner(Margin::new(gap, 0));

        let typing = matches!(state.get_pane(), Pane::Search);
        if tracklist && !theme.has_borders() && (minimal || on_list) && !typing {
            let ink = (end - offset) as u16 * row_height - (row_height - bar_height) + open;
            let rail = Rect {
                x: bar.x,
                width: 1,
                height: rows_area.height.min(ink),
                ..rows_area
            };
            paint_rail(buf, rail, theme.rail());
            fade_edges(buf, rail, bg, offset > 0, end < total);
        }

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

            paint_cursor(
                buf,
                bar,
                match cursor_on_marked(state) {
                    true => theme.cursor_on_marked_bg(),
                    false => theme.cursor_bg(),
                },
                bg,
                theme.accent,
                true,
            );
        }
    }
}

fn empty_search(area: Rect, buf: &mut Buffer, state: &UiState, theme: &DisplayTheme) {
    let (title, hint) = match state.search.is_ready() {
        true => (
            format!("No songs match “{}”", state.search.get()),
            "esc  close",
        ),
        false => ("Search your library".to_string(), "title, artist or album"),
    };
    let message = Text::from(vec![
        Line::from(title).fg(theme.text_primary),
        Line::from(hint).fg(theme.text_muted_lit()),
    ]);
    let area = area.centered_vertically(Constraint::Length(2));
    message.centered().render(area, buf);
}

pub(super) fn cursor_on_marked(state: &UiState) -> bool {
    state
        .nav
        .table_pos
        .selected()
        .is_some_and(|i| state.get_multi_select_indices().contains(&i))
}
