use crate::{
    DurationStyle, get_readable_duration,
    theme::fade_out,
    ui_state::{Mode, Pane, Root, RowKind, UiState},
};
use ratatui::{
    buffer::Buffer,
    layout::{
        Constraint::{Fill, Length},
        Layout, Rect,
    },
    style::Stylize,
    text::{Line, Span},
    widgets::{StatefulWidget, Widget},
};
use unicode_width::UnicodeWidthStr;

pub struct BreadCrumbs;

const CRUMB_SEP: &str = " › ";
const SECTIONS: usize = 2; // library, albums
const NAMES_MIN: usize = 30;
const TITLE_HEIGHT: u16 = 4; // trail, gap, title, details

struct Header {
    trail: Vec<Span<'static>>,
    right: String,
    title: Option<(String, String)>,
}

impl BreadCrumbs {
    /// Albums, artists and playlists get a title block. Everything else is one row.
    pub fn height(state: &UiState) -> u16 {
        match header(state).title {
            // A border needs a gap of its own. Otherwise the list brings one.
            Some(_) => TITLE_HEIGHT + state.borders_enabled() as u16,
            None => 1,
        }
    }
}

impl StatefulWidget for BreadCrumbs {
    type State = UiState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        if area.is_empty()
            || !matches!(state.get_mode(), Mode::Queue | Mode::Library | Mode::Search)
        {
            return;
        }

        let theme = state.theme.get_display_theme(true);
        let Header {
            mut trail,
            right,
            title,
        } = header(state);

        if let Some((title, details)) = title {
            let title = Span::from(title).fg(theme.text_primary).bold();
            if area.height < TITLE_HEIGHT {
                // Short windows only get one row, so the title joins the trail.
                trail.push(title);
            } else {
                let [_, _, title_row, details_row, _] = area.layout(&Layout::vertical([
                    Length(1),
                    Fill(1),
                    Length(1),
                    Length(1),
                    Length((area.height > TITLE_HEIGHT) as u16),
                ]));
                let title = fade_out(title, area.width as usize, theme.bg_global, theme.dark);
                Line::from(title).centered().render(title_row, buf);
                Line::from(details)
                    .centered()
                    .fg(theme.text_muted)
                    .render(details_row, buf);
            }
        }

        let right = Line::from(right).fg(theme.text_muted).right_aligned();
        let mut room = area.width as usize;
        if right.width() > 0 {
            room = room.saturating_sub(right.width() + 1);
        }

        // The sections stay put and long names give way. Only very narrow trails drop a section.
        let mut names = trail.split_off(SECTIONS.min(trail.len()));
        let width = |crumbs: &[Span]| -> usize {
            crumbs.iter().map(|c| c.width() + CRUMB_SEP.width()).sum()
        };
        let least = width(&names).min(NAMES_MIN);
        while trail.len() + names.len() > 1
            && !trail.is_empty()
            && width(&trail) + least > room + CRUMB_SEP.width()
        {
            trail.remove(0);
        }
        room = (room + CRUMB_SEP.width()).saturating_sub(width(&trail));

        let text_room = room.saturating_sub(names.len() * CRUMB_SEP.width());
        let rooms = match names[..] {
            [ref a, ref b] => {
                let (a, b, half) = (a.width(), b.width(), text_room / 2);
                match a <= half {
                    true => vec![a, text_room - a],
                    false => vec![text_room - b.min(half), b.min(half)],
                }
            }
            _ => vec![text_room; names.len()],
        };

        let mut line = Line::default();
        let sections = trail.into_iter().map(|crumb| vec![crumb]);
        let names = names
            .drain(..)
            .zip(rooms)
            .map(|(name, room)| fade_out(name, room, theme.bg_global, theme.dark));
        for (i, crumb) in sections.chain(names).enumerate() {
            if i > 0 {
                line.push_span(CRUMB_SEP.fg(theme.text_muted));
            }
            line.extend(crumb);
        }

        // A Line's style covers its whole row, so the label goes first.
        right.render(area, buf);
        line.render(area, buf);
    }
}

fn header(state: &UiState) -> Header {
    let theme = state.theme.get_display_theme(true);
    let root = state.get_selected_root();
    let pane = match state.get_pane() {
        Pane::Popup => &state.popup.cached,
        pane => pane,
    };

    let muted = |s: &str| Span::from(s.to_string()).fg(theme.text_muted);
    let current = |s: &str| Span::from(s.to_string()).fg(theme.text_primary).bold();

    if *pane == Pane::SideBar {
        return Header {
            trail: vec![muted("Library"), current(root.label())],
            right: match root {
                Root::Library => state.nav.get_album_sort().to_string(),
                Root::Playlist => String::new(),
            },
            title: None,
        };
    }

    if *state.get_mode() == Mode::Search {
        return Header {
            trail: vec![
                muted("Library"),
                Span::from("Search").fg(theme.text_muted_lit),
            ],
            right: String::new(),
            title: None,
        };
    }

    let decorator = &state.theme.icons().decorator;
    let tracks = format!(
        "{} tracks {decorator} {}",
        state.get_legal_songs().len(),
        get_readable_duration(state.get_legal_songs_dur(), DurationStyle::Clean)
    );

    if *state.get_mode() != Mode::Library {
        return Header {
            trail: vec![muted("Library"), current("Queue")],
            right: tracks,
            title: None,
        };
    }

    let mut trail = vec![muted("Library"), muted(root.label())];
    let title = if let Some(album) = state.get_selected_album() {
        trail.push(Span::from(album.artist.to_string()).fg(theme.text_secondary));
        let year = album
            .year
            .map_or(String::new(), |y| format!("{y} {decorator} "));
        Some((album.title.to_string(), format!("{year}{tracks}")))
    } else if let Some(playlist) = state.get_selected_playlist() {
        Some((playlist.name.clone(), tracks))
    } else if let Some(RowKind::Artist { name, children }) = state.selected_row().map(|r| &r.kind) {
        trail.push(Span::from(name.to_string()).fg(theme.text_secondary));
        let details = format!("{} albums {decorator} {tracks}", children.len());
        Some(("All tracks".to_string(), details))
    } else {
        None
    };
    Header {
        trail,
        right: String::new(),
        title,
    }
}
