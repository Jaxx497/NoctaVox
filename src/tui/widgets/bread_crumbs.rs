use crate::{
    DurationStyle, get_readable_duration,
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

pub struct BreadCrumbs;

const CRUMB_SEP: &str = " › ";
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
            Some(_) => TITLE_HEIGHT,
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
            mut right,
            title,
        } = header(state);

        if let Some((title, details)) = title {
            let title = Span::from(title).fg(theme.text_primary).bold();
            if area.height < TITLE_HEIGHT {
                // Short windows only get one row, so the title joins the trail.
                trail.push(title);
                right.clear();
            } else {
                let [_, _, title_row, details_row] = area.layout(&Layout::vertical([
                    Length(1),
                    Fill(1),
                    Length(1),
                    Length(1),
                ]));
                Line::from(title).centered().render(title_row, buf);
                Line::from(details)
                    .centered()
                    .fg(theme.text_muted)
                    .render(details_row, buf);
            }
        }

        let right = Line::from(right).fg(theme.text_muted).right_aligned();
        let crumbs = |trail: &[Span<'static>]| {
            let mut line = Line::default();
            for (i, crumb) in trail.iter().enumerate() {
                if i > 0 {
                    line.push_span(CRUMB_SEP.fg(theme.text_muted));
                }
                line.push_span(crumb.clone());
            }
            line
        };

        // Drop crumbs from the left until the rest fits.
        let room = (area.width as usize).saturating_sub(right.width() + 1);
        while trail.len() > 1 && crumbs(&trail).width() > room {
            trail.remove(0);
        }

        // A Line's style covers its whole row, so the label goes first.
        right.render(area, buf);
        crumbs(&trail).render(area, buf);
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
                Span::from("Search").fg(theme.text_muted_lit()),
            ],
            right: String::new(),
            title: None,
        };
    }

    let tracks = format!(
        "{} tracks · {}",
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
        let year = album.year.map_or(String::new(), |y| format!("{y} · "));
        Some((album.title.to_string(), format!("{year}{tracks}")))
    } else if let Some(playlist) = state.get_selected_playlist() {
        Some((playlist.name.clone(), tracks))
    } else if let Some(RowKind::Artist { name, children }) = state.selected_row().map(|r| &r.kind) {
        trail.push(Span::from(name.to_string()).fg(theme.text_secondary));
        let details = format!("{} albums · {tracks}", children.len());
        Some(("All tracks".to_string(), details))
    } else {
        None
    };
    let right = match state.playback.queue_len() {
        0 => String::new(),
        n => format!("{} {n}", state.theme.icons().queued),
    };

    Header {
        trail,
        right,
        title,
    }
}

// use crate::{
//     theme::fade_color,
//     ui_state::{Mode, Pane, Root, UiState},
// };
// use ratatui::{
//     buffer::Buffer,
//     layout::Rect,
//     style::Stylize,
//     text::{Line, Span},
//     widgets::{StatefulWidget, Widget},
// };
// use unicode_width::UnicodeWidthStr;
//
// pub struct BreadCrumbs;
//
// const CRUMB_SEP: &str = "  ";
//
// impl StatefulWidget for BreadCrumbs {
//     type State = UiState;
//
//     fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
//         if !matches!(state.get_mode(), Mode::Queue | Mode::Library) {
//             return;
//         }
//
//         let theme = state.theme.get_display_theme(true);
//         let top_level = state.get_selected_root();
//
//         let bc_highlight = fade_color(theme.dark, theme.accent, 0.85);
//         let dimmed = fade_color(theme.dark, theme.text_muted, 0.75);
//
//         let right_label = match top_level {
//             Root::Library => state.nav.get_album_sort().to_string(),
//             Root::Playlist => format!("{} {}", state.playlists.len(), state.theme.icons().upcoming),
//         };
//
//         let spans = match state.get_pane() {
//             Pane::SideBar => {
//                 let padding =
//                     area.width
//                         .saturating_sub(top_level.label().width() as u16)
//                         .saturating_sub(right_label.width() as u16) as usize;
//
//                 vec![
//                     Span::from(top_level.label()).fg(bc_highlight).underlined(),
//                     Span::raw(" ".repeat(padding)),
//                     Span::from(right_label).fg(dimmed),
//                 ]
//             }
//
//             Pane::TrackList => match state.get_mode() {
//                 Mode::Library => {
//                     let crumb = if let Some(album) = state.get_selected_album() {
//                         Vec::from([
//                             Span::from(album.title.as_ref())
//                                 .fg(bc_highlight)
//                                 .underlined(),
//                             Span::from(" [").fg(theme.text_muted),
//                             Span::from(album.get_album_artist()).fg(theme.text_muted),
//                             Span::from("]").fg(theme.text_muted),
//                         ])
//                     } else if let Some(playlist) = state.get_selected_playlist() {
//                         Vec::from([Span::from(playlist.name.clone()).fg(bc_highlight)])
//                     } else if let Some(artist) = state.get_selected_group_label() {
//                         Vec::from([
//                             Span::from(artist.to_string()).fg(bc_highlight).underlined(),
//                             Span::from(" [All tracks]").fg(theme.text_muted),
//                         ])
//                     } else {
//                         Vec::new()
//                     };
//
//                     let mut spans = Vec::from([Span::from(top_level.label()).fg(theme.text_muted)]);
//                     if !crumb.is_empty() {
//                         spans.push(Span::from(CRUMB_SEP).fg(theme.text_muted));
//                         spans.extend(crumb);
//                     }
//                     spans
//                 }
//
//                 Mode::Queue => {
//                     let queue_len = state.playback.queue_len();
//                     Vec::from([
//                         Span::from("Queue (").fg(theme.text_muted),
//                         Span::from(queue_len.to_string()).fg(theme.text_muted),
//                         Span::from(" tracks)").fg(theme.text_muted),
//                     ])
//                 }
//                 _ => return,
//             },
//             _ => return,
//         };
//
//         Line::from(spans).render(area, buf);
//     }
// }
