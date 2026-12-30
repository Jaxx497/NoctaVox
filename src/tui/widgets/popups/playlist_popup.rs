use crate::{
    theme::fade_out,
    tui::widgets::{
        empty_message,
        popup::{popup_confirm, popup_frame, popup_input, popup_list},
    },
    ui_state::{PlaylistAction, PopupType, UiState},
};
use ratatui::{buffer::Buffer, layout::Rect, style::Stylize, text::Line, widgets::StatefulWidget};

const INPUT_WIDTH: u16 = 40;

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
        }
    }
}
