use crate::{
    library::Album,
    theme::{DisplayTheme, fade_color, fade_edges, fade_out, paint_cursor, paint_rail},
    tui::widgets::sidebar::{
        KILL_WIDTH_ALBUM, KILL_WIDTH_PLAYLIST, create_sidebar_block, create_standard_list,
        get_padding, render_header,
    },
    ui_state::{AlbumSort, LayoutStyle, Pane, RowKind, SidebarRow, UiState},
};
use ratatui::{
    layout::{Margin, Rect},
    style::{Color, Modifier, Stylize},
    text::{Line, Span},
    widgets::{ListItem, ListState, StatefulWidget},
};
use unicode_width::UnicodeWidthStr;

pub struct SideBarHandler;
impl StatefulWidget for SideBarHandler {
    type State = UiState;

    fn render(
        self,
        area: ratatui::prelude::Rect,
        buf: &mut ratatui::prelude::Buffer,
        state: &mut Self::State,
    ) {
        let focus = matches!(&state.get_pane(), Pane::SideBar);
        let theme = state.theme.get_display_theme(focus);

        let bg = surface(state, theme);

        let len = state.nav.sidebar.rows.len();
        let block = create_sidebar_block(state, theme);
        let inner = block.inner(area);

        // A taller window scrolls back rather than leave space under the last row.
        let mut room = inner.height;
        let fits = (state.nav.sidebar.rows.iter().rev())
            .map_while(|row| {
                room = room.checked_sub(state.row_height(row))?;
                Some(())
            })
            .count()
            .max(1);
        let offset = (state.nav.sidebar.pos.offset()).min(len.saturating_sub(fits));
        let selected = state.nav.sidebar.pos.selected();
        let sel = selected.unwrap_or(offset).min(len.saturating_sub(1));
        let reach = area.height as usize + 1;
        let start = offset.min(sel).saturating_sub(reach);
        let end = (offset.max(sel) + reach).min(len);

        let items = state.nav.sidebar.rows[start..end]
            .iter()
            .enumerate()
            .map(|(i, row)| render_row(row, state, area, theme, selected == Some(start + i)))
            .collect();

        let (mark, cursor_bg) = (theme.accent, theme.cursor_bg());

        let list = create_standard_list(items, area, block);

        let mut local = ListState::default()
            .with_offset(offset - start)
            .with_selected(selected.map(|_| sel - start));

        StatefulWidget::render(list, area, buf, &mut local);
        render_header(area, buf, state, theme);
        *state.nav.sidebar.pos.offset_mut() = start + local.offset();

        let offset = state.nav.sidebar.pos.offset();
        let rows_below = state.nav.sidebar.rows.get(offset..).unwrap_or_default();
        let height: usize = rows_below
            .iter()
            .map(|r| state.row_height(r) as usize)
            .sum();
        fade_edges(buf, inner, bg, offset > 0, height > inner.height as usize);

        if !theme.has_borders() && (focus || state.layout == LayoutStyle::Minimal) {
            let rail = Rect {
                x: area.x,
                width: 1,
                height: inner.height.min(height as u16),
                ..inner
            };
            paint_rail(buf, rail, theme.rail());
            fade_edges(buf, rail, bg, offset > 0, height > inner.height as usize);
        }

        if let Some(rect) = selected_row_rect(state, inner) {
            let gap = if theme.has_borders() { 2 } else { 0 };
            let bar = Rect {
                y: rect.y,
                height: rect.height,
                ..area.inner(Margin::new(gap, 0))
            };
            paint_cursor(buf, bar, cursor_bg, bg, mark, focus);
        }
    }
}

fn selected_row_rect(state: &UiState, inner: Rect) -> Option<Rect> {
    let rows = &state.nav.sidebar.rows;
    let selected = state.nav.sidebar.pos.selected()?;
    let offset = state.nav.sidebar.pos.offset();

    let above: u16 = rows
        .get(offset..selected)?
        .iter()
        .map(|row| state.row_height(row))
        .sum();

    let y = inner.y + above;
    let height = state
        .row_height(rows.get(selected)?)
        .min(inner.bottom().saturating_sub(y));

    Some(Rect { y, height, ..inner })
}

fn render_row(
    row: &SidebarRow,
    state: &UiState,
    area: Rect,
    theme: &DisplayTheme,
    cursor: bool,
) -> ListItem<'static> {
    let (muted, title_mod) = cursor_style(theme, cursor);
    let icons = state.theme.icons();
    let key = row.collapse_key();
    let folded = key
        .as_ref()
        .is_some_and(|k| state.nav.sidebar.collapsed.contains(k));

    let glyph: &str = match (key.is_some(), folded) {
        (false, _) => " ",
        (true, true) => &icons.collapsed,
        (true, false) => &icons.expanded,
    };
    // Artists sit one step in from the section headings. Flat lists don't need to.
    let indent = match row.kind {
        RowKind::Artist { .. } | RowKind::LoneAlbum { .. } => 1,
        _ => row.depth.saturating_sub(1) * 2,
    };
    let prefix = row_prefix(indent, glyph);
    let bg = surface(state, theme);
    let prefix_w = prefix.width() as u16;

    let p = get_padding(&state.layout, theme.border_display);
    let padding = p.left + p.right + (if theme.has_borders() { 2 } else { 0 });

    let room = area.width.saturating_sub(prefix_w + padding) as usize;

    match &row.kind {
        RowKind::Category(root) => {
            let label = root.label().to_uppercase();

            ListItem::new(Line::from_iter([
                Span::from(prefix).fg(muted),
                Span::from(label).underlined().fg(theme.accent).bold(),
            ]))
        }

        RowKind::Artist { name, .. } => {
            let inside = state
                .get_selected_album()
                .is_some_and(|a| a.artist == *name);
            let mut name = Span::from(name.to_string())
                .fg(theme.text_secondary)
                .add_modifier(title_mod);
            if inside {
                name = name.underlined();
            }

            let mut line = Line::from(Span::from(prefix).fg(muted));
            line.extend(fade_out(name, room, bg, theme.dark));
            ListItem::new(line)
        }

        RowKind::LoneAlbum { artist, id } => {
            let Some(album) = state.library().albums.get(id) else {
                return ListItem::new("");
            };

            let artist = Span::from(artist.to_string())
                .fg(theme.text_secondary)
                .add_modifier(title_mod);
            let mut artist_line = Line::from(Span::from(prefix).fg(muted));
            artist_line.extend(fade_out(artist, room, bg, theme.dark));

            match folded {
                true => ListItem::new(artist_line),
                false => ListItem::new(vec![
                    artist_line,
                    album_line(
                        album,
                        row_prefix(indent + 1, " "),
                        padding,
                        area,
                        state,
                        theme,
                        cursor,
                    ),
                ]),
            }
        }

        RowKind::Album(id) => {
            let Some(album) = state.library().albums.get(id) else {
                return ListItem::new("");
            };

            ListItem::new(album_line(
                album, prefix, padding, area, state, theme, cursor,
            ))
        }

        RowKind::Playlist(id) => {
            let Some(playlist) = state.playlists.get(id) else {
                return ListItem::new("");
            };

            let song_count = playlist.len();
            let count_str = match area.width > KILL_WIDTH_PLAYLIST {
                false => String::new(),
                true => song_count.to_string(),
            };
            let count_w = count_str.width();

            let name = Span::from(playlist.name.clone())
                .fg(theme.text_primary)
                .add_modifier(title_mod);
            let name = fade_out(name, room.saturating_sub(count_w + 1), bg, theme.dark);
            let name_w: usize = name.iter().map(|s| s.width()).sum();
            let gap = room.saturating_sub(name_w + count_w);

            let mut line = Line::from(prefix);
            line.extend(name);
            line.push_span(" ".repeat(gap));
            line.push_span(count_str.fg(accent_color(theme, cursor)));
            ListItem::new(line)
        }
    }
}

/// The cursor's row keeps its colors, with a bold name and stronger muted text.
fn cursor_style(theme: &DisplayTheme, cursor: bool) -> (Color, Modifier) {
    match cursor {
        true => (theme.text_muted_lit, Modifier::BOLD),
        false => (theme.text_muted, Modifier::empty()),
    }
}

/// Years and counts.
fn accent_color(theme: &DisplayTheme, cursor: bool) -> Color {
    match cursor {
        true => theme.accent,
        false => fade_color(theme.dark, theme.accent, 0.7),
    }
}

fn row_prefix(indent: u8, glyph: &str) -> String {
    format!("{}{glyph} ", " ".repeat(indent as usize))
}

fn surface(state: &UiState, theme: &DisplayTheme) -> Color {
    match state.layout {
        LayoutStyle::Traditional => theme.bg,
        LayoutStyle::Minimal => theme.bg_global,
    }
}

fn album_line(
    album: &Album,
    prefix: String,
    padding: u16,
    area: Rect,
    state: &UiState,
    theme: &DisplayTheme,
    cursor: bool,
) -> Line<'static> {
    let (_, title_mod) = cursor_style(theme, cursor);
    let prefix_w = prefix.width() as u16;

    // Grouped by artist, the year sits on the right. Flat lists put it in front.
    let leads = state.nav.get_album_sort() != AlbumSort::Artist;
    let year = match (album.year.filter(|y| *y != 0), leads) {
        (None, true) => "????".to_string(),
        (_, false) if area.width < KILL_WIDTH_ALBUM => String::new(),
        (year, _) => year.map_or(String::new(), |y| format!("{y:>4}")),
    };
    let title = match album.title.is_empty() {
        true => album.get_album_artist().to_string() + " [Unknown Album]",
        false => album.title.to_string(),
    };

    let room = area.width.saturating_sub(prefix_w + padding) as usize;
    let gap = if year.is_empty() { 0 } else { 2 };
    let title = Span::from(title)
        .fg(theme.text_primary)
        .add_modifier(title_mod);
    let title = fade_out(
        title,
        room.saturating_sub(year.width() + gap),
        surface(state, theme),
        theme.dark,
    );
    let title_w: usize = title.iter().map(|s| s.width()).sum();
    let fill = " ".repeat(room.saturating_sub(title_w + year.width()));
    let year = year.fg(accent_color(theme, cursor));

    let mut line = Line::from(prefix);
    if leads {
        line.push_span(year);
        line.push_span("  ");
        line.extend(title);
    } else {
        line.extend(title);
        line.push_span(fill);
        line.push_span(year);
    }
    line
}
