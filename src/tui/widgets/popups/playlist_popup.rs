use crate::{
    theme::fade_out,
    tui::widgets::{
        empty_message,
        popup::{popup_confirm, popup_frame, popup_input, popup_list, popup_rows, text_field},
    },
    ui_state::{PlaylistAction, PopupType, UiState},
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Text},
    widgets::{StatefulWidget, Widget},
};
use unicode_width::UnicodeWidthStr;

const INPUT_WIDTH: u16 = 40;
const PATH_WIDTH: u16 = 64;
const MISSED_ROWS: usize = 8;

pub struct PlaylistPopup;
impl StatefulWidget for PlaylistPopup {
    type State = UiState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let PopupType::Playlist(action) = &state.popup.current else {
            return;
        };
        let theme = state.theme.get_display_theme(true);
        let selected = state.get_selected_playlist().map(|p| p.name.clone());

        match action {
            PlaylistAction::Create | PlaylistAction::CreateWithSongs => {
                let hints = [("enter", "create"), ("esc", "cancel")];
                let text = ("Name".into(), INPUT_WIDTH);
                let input = &mut state.popup.input;
                popup_input(area, buf, theme, "New Playlist", &hints, text, input);
            }
            PlaylistAction::AddSong if state.playlists.is_empty() => {
                state.popup.selection.select(None);
                let hints = [("c", "new"), ("esc", "close")];
                let inner = popup_frame(area, buf, theme, "Add to Playlist", &hints, (36, 4));
                empty_message(
                    inner,
                    buf,
                    theme,
                    "No playlists yet",
                    "press c to create one",
                );
            }
            PlaylistAction::AddSong => {
                let hints = [("enter", "add"), ("c", "new"), ("esc", "close")];
                let names = state.playlists.values().map(|p| p.name.clone());
                let list = names.collect();
                let selection = &mut state.popup.selection;
                popup_list(area, buf, theme, "Add to Playlist", &hints, list, selection);
            }
            PlaylistAction::Delete => {
                let Some(name) = selected else { return };
                let hints = [("enter", "delete"), ("esc", "cancel")];
                let text = ("Delete this playlist?", name.as_str(), "");
                popup_confirm(area, buf, theme, "Delete Playlist", &hints, text);
            }
            PlaylistAction::Rename => {
                let Some(name) = selected else { return };
                let hints = [("enter", "rename"), ("esc", "cancel")];
                let mut label = Line::from("New name for ");
                let room = INPUT_WIDTH as usize - label.width();
                label.extend(fade_out(name.fg(theme.accent), room, theme.bg, theme.dark));
                let text = (label, INPUT_WIDTH);
                let input = &mut state.popup.input;
                popup_input(area, buf, theme, "Rename Playlist", &hints, text, input);
            }
            PlaylistAction::Import => {
                let taken = state.name_taken(state.popup.name.lines()[0].trim());
                let mut hints = vec![("tab", "switch"), ("enter", "import"), ("esc", "cancel")];
                if taken {
                    hints.remove(1);
                }
                let size = (PATH_WIDTH, 10);
                let inner = popup_frame(area, buf, theme, "Import Playlist", &hints, size);
                // Spaced like the other prompts, and the gaps give way first
                let [file, _, path, path_rule, _, label, _, name, name_rule] =
                    inner.layout(&Layout::vertical([
                        Constraint::Length(1),
                        Constraint::Fill(1),
                        Constraint::Length(1),
                        Constraint::Length(1),
                        Constraint::Fill(2),
                        Constraint::Length(1),
                        Constraint::Fill(1),
                        Constraint::Length(1),
                        Constraint::Length(1),
                    ]));

                let popup = &mut state.popup;
                let on_name = popup.on_name;
                "Path to an .m3u or .csv file"
                    .fg(theme.text_muted_lit)
                    .render(file, buf);
                text_field((path, path_rule), buf, theme, &mut popup.input, !on_name);
                "Playlist name".fg(theme.text_muted_lit).render(label, buf);
                text_field((name, name_rule), buf, theme, &mut popup.name, on_name);

                // A red underline and badge, in the theme's error colour
                if taken {
                    buf.set_style(name_rule, Style::new().fg(theme.bg_error));
                    let badge = " ✕ already taken ".fg(Color::White).bg(theme.bg_error);
                    let width = badge.width() as u16;
                    let spot = Rect {
                        x: name_rule.right().saturating_sub(width + 2),
                        width,
                        ..name_rule
                    };
                    badge.bold().render(spot.intersection(name_rule), buf);
                }
            }
            PlaylistAction::Done {
                title,
                summary,
                path,
                to,
                missed,
            } => {
                let hints: &[_] = match missed.is_empty() {
                    true => &[("enter", "close")],
                    false => &[("j k", "scroll"), ("esc", "close")],
                };
                let longest = missed.iter().map(|m| m.width()).max().unwrap_or(0);
                let width = path.width().max(longest.min(PATH_WIDTH as usize)) as u16;
                // A blank row and a heading go above the missed songs
                let below = match missed.len() {
                    0 => 0,
                    n => n.min(MISSED_ROWS) as u16 + 2,
                };
                let head = 2 + to.is_some() as u16;
                let size = (width.max(INPUT_WIDTH), head + below);
                let inner = popup_frame(area, buf, theme, title, hints, size);
                // A path too long for the window is cut to its file name
                let path = match path.width() > inner.width as usize {
                    true => path.rsplit(['/', '\\']).next().unwrap_or(path),
                    false => path,
                };
                let mut lines = vec![
                    Line::from(summary.as_str()).fg(theme.text_primary),
                    Line::from(path).fg(theme.text_muted_lit),
                ];
                if let Some((word, name)) = to {
                    lines.push(Line::from(vec![
                        word.fg(theme.text_primary),
                        name.as_str().fg(theme.accent),
                    ]));
                }
                Text::from(lines).centered().render(inner, buf);

                if !missed.is_empty() {
                    let [_, label, list] = inner.layout(&Layout::vertical([
                        Constraint::Length(head + 1),
                        Constraint::Length(1),
                        Constraint::Fill(1),
                    ]));
                    "Not found:".fg(theme.text_muted_lit).render(label, buf);
                    let names = missed.clone();
                    let selection = &mut state.popup.selection;
                    popup_rows(list, buf, theme, names, selection);
                }
            }
            PlaylistAction::Export => {
                let Some(name) = selected else { return };
                let hints = [("enter", "save"), ("esc", "cancel")];
                let mut label = Line::from("Save ");
                let room = INPUT_WIDTH as usize;
                label.extend(fade_out(name.fg(theme.accent), room, theme.bg, theme.dark));
                label.push_span(" as");
                let text = (label, PATH_WIDTH);
                let input = &mut state.popup.input;
                popup_input(area, buf, theme, "Export Playlist", &hints, text, input);
            }
            PlaylistAction::Overwrite(file) => {
                let name = file.file_name().unwrap_or_default().to_string_lossy();
                let hints = [("enter", "replace"), ("esc", "cancel")];
                let text = ("Replace this file?", name.as_ref(), "");
                popup_confirm(area, buf, theme, "Export Playlist", &hints, text);
            }
        }
    }
}
