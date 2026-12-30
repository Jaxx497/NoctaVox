use crate::{
    strip_win_prefix,
    tui::widgets::{
        empty_message,
        popup::{popup_confirm, popup_frame, popup_input, popup_list},
    },
    ui_state::{SettingsMode, UiState},
};
use ratatui::{buffer::Buffer, layout::Rect, widgets::StatefulWidget};

pub struct RootManager;
impl StatefulWidget for RootManager {
    type State = UiState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let theme = state.theme.get_display_theme(true);
        let roots = state.get_roots();
        let mut names = roots.iter().map(|r| strip_win_prefix(r).to_string());

        match state.get_settings_mode() {
            Some(SettingsMode::ViewRoots) if roots.is_empty() => {
                let hints = [("a", "add"), ("esc", "close")];
                let inner = popup_frame(area, buf, theme, "Music Folders", &hints, (36, 4));
                empty_message(
                    inner,
                    buf,
                    theme,
                    "No music folders yet",
                    "press a to add one",
                );
            }
            Some(SettingsMode::ViewRoots) => {
                let hints = [("a", "add"), ("d", "remove"), ("esc", "close")];
                let list = names.collect();
                let selection = &mut state.popup.selection;
                popup_list(area, buf, theme, "Music Folders", &hints, list, selection);
            }
            Some(SettingsMode::AddRoot) => {
                let hints = [("enter", "add"), ("esc", "back")];
                let label = "Path to a folder with music in it".into();
                let text = (label, 56);
                let input = &mut state.popup.input;
                popup_input(area, buf, theme, "Add Folder", &hints, text, input);
            }
            Some(SettingsMode::RemoveRoot) => {
                let hints = [("enter", "remove"), ("esc", "back")];
                let selected = state.popup.selection.selected().unwrap_or(0);
                let name = names.nth(selected).unwrap_or_default();
                let note = "Its songs will be removed from your library.";
                let text = ("Remove this folder?", name.as_str(), note);
                popup_confirm(area, buf, theme, "Remove Folder", &hints, text);
            }
            None => (),
        }
    }
}
