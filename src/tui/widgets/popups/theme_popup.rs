use ratatui::{buffer::Buffer, layout::Rect, widgets::StatefulWidget};

use crate::{tui::widgets::popup::popup_list, ui_state::UiState};

pub struct ThemeManager;
impl StatefulWidget for ThemeManager {
    type State = UiState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let theme = state.theme.get_display_theme(true);
        let names = state.theme.theme_lib.iter().map(|t| t.name.clone());
        let list = names.collect();
        let hints = [("j k", "browse"), ("enter", "close")];
        popup_list(
            area,
            buf,
            theme,
            "Themes",
            &hints,
            list,
            &mut state.popup.selection,
        );
    }
}
