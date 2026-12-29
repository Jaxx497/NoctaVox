use crate::{
    library::Album,
    theme::{DisplayTheme, fade_color, fade_edges, paint_cursor, paint_rail},
    truncate_at_last_space,
    tui::widgets::sidebar::{
        KILL_WIDTH_ALBUM, KILL_WIDTH_PLAYLIST, create_sidebar_block, create_standard_list,
        get_padding,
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

        let bg = match state.layout {
            LayoutStyle::Traditional => theme.bg,
            LayoutStyle::Minimal => theme.bg_global,
        };

        let len = state.nav.sidebar.rows.len();
        let offset = state.nav.sidebar.pos.offset().min(len.saturating_sub(1));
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

        let block = create_sidebar_block(state, theme, area);
        let inner = block.inner(area);
        let (mark, cursor_bg) = (theme.accent, theme.cursor_bg());

        let list = create_standard_list(items, area, block);

        let mut local = ListState::default()
            .with_offset(offset - start)
            .with_selected(selected.map(|_| sel - start));

        StatefulWidget::render(list, area, buf, &mut local);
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
    let prefix = row_prefix(row.depth, glyph);
    let prefix_w = prefix.width() as u16;

    let p = get_padding(&state.layout, theme.border_display);
    let padding = p.left + p.right + (if theme.has_borders() { 2 } else { 0 });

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
            let name_span = match inside {
                true => Span::from(name.to_string())
                    .fg(theme.text_secondary)
                    .underlined(),
                false => Span::from(name.to_string()).fg(theme.text_secondary),
            };

            ListItem::new(Line::from_iter([
                Span::from(prefix).fg(muted),
                name_span.add_modifier(title_mod),
            ]))
        }

        RowKind::LoneAlbum { artist, id } => {
            let Some(album) = state.library().albums.get(id) else {
                return ListItem::new("");
            };

            let artist_line = Line::from_iter([
                Span::from(prefix).fg(muted),
                Span::from(artist.to_string()).fg(theme.text_secondary),
            ]);

            match folded {
                true => ListItem::new(artist_line.add_modifier(title_mod)),
                false => ListItem::new(vec![
                    artist_line,
                    album_line(
                        album,
                        row_prefix(row.depth + 1, " "),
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
                true => match state.layout {
                    LayoutStyle::Traditional => format!("({song_count})"),
                    LayoutStyle::Minimal => format!("{song_count}"),
                },
            };
            let count_w = count_str.width() as u16;

            let max_name_width =
                area.width.saturating_sub(count_w + padding + prefix_w + 1) as usize;
            let name = match playlist.name.width() > max_name_width {
                true => truncate_at_last_space(&playlist.name, max_name_width),
                false => playlist.name.to_string(),
            };

            let gap = area
                .width
                .saturating_sub(padding)
                .saturating_sub(prefix_w)
                .saturating_sub(name.width() as u16)
                .saturating_sub(count_w) as usize;

            ListItem::new(Line::from_iter([
                Span::from(prefix),
                Span::from(name)
                    .fg(theme.text_secondary)
                    .add_modifier(title_mod),
                Span::from(" ".repeat(gap)),
                Span::from(count_str).fg(muted),
            ]))
        }
    }
}

/// The cursor's row keeps its colors, with a bold name and stronger muted text.
fn cursor_style(theme: &DisplayTheme, cursor: bool) -> (Color, Modifier) {
    match cursor {
        true => (theme.text_muted_lit(), Modifier::BOLD),
        false => (theme.text_muted, Modifier::empty()),
    }
}

fn row_prefix(depth: u8, glyph: &str) -> String {
    let indent = " ".repeat(depth as usize);
    format!("{indent}{glyph} ")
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
    let (muted, title_mod) = cursor_style(theme, cursor);
    let fade = |color, factor| match cursor {
        true => color,
        false => fade_color(theme.dark, color, factor),
    };
    let prefix_w = prefix.width() as u16;

    let mut year = album.year.map_or("????".to_string(), |y| format!("{y}"));
    let mut album_title = match album.title.is_empty() {
        true => album.get_album_artist().to_string() + " [Unknown Album]",
        false => album.title.to_string(),
    };

    match area.width < KILL_WIDTH_ALBUM {
        true => year.clear(),
        false => {
            album_title = truncate_at_last_space(
                &album_title,
                area.width.saturating_sub(prefix_w + padding + 5) as usize,
            );
        }
    }

    let gap = area
        .width
        .saturating_sub((album_title.width() + year.width()) as u16 + padding + prefix_w)
        as usize;

    let album_title = Span::from(album_title).add_modifier(title_mod);

    match state.nav.get_album_sort() {
        AlbumSort::Title => Line::from_iter([
            Span::from(prefix),
            Span::from(year).fg(muted),
            Span::from(format!(" {} ", state.theme.icons().decorator)).fg(muted),
            album_title.fg(theme.text_secondary),
        ]),
        AlbumSort::Year => Line::from_iter([
            Span::from(prefix),
            Span::from(year).fg(theme.text_secondary),
            Span::from(format!(" {} ", state.theme.icons().decorator)).fg(muted),
            album_title.fg(fade(theme.text_primary, 0.8)),
        ]),
        AlbumSort::Artist => Line::from_iter([
            Span::from(prefix),
            album_title.fg(theme.text_primary),
            Span::from(" ".repeat(gap)),
            Span::from(year).fg(fade(theme.accent, 0.7)),
        ]),
    }
}
