mod bread_crumbs;
mod player;
mod popup;
mod popups;
mod progress;
mod search;
mod sidebar;
mod tracklist;

pub use bread_crumbs::BreadCrumbs;
pub use player::{render_fullscreen, render_minimal, render_status, render_traditional};
pub use popup::PopupManager;
pub use popups::{ErrorMsg, KeymapGuide, PlaylistPopup, RootManager, ThemeManager, UserStats};
pub use progress::Progress;
pub use search::SearchBar;
pub use sidebar::SideBarHandler;
pub use tracklist::{SongTable, section_lines};

use crate::{
    theme::DisplayTheme,
    ui::{LayoutStyle, UiState},
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::{Color, Stylize},
    text::{Line, Text},
    widgets::Widget,
};

/// What a list shows when there is nothing in it.
fn empty_message(area: Rect, buf: &mut Buffer, theme: &DisplayTheme, message: &str, hint: &str) {
    let area = area.centered_vertically(Constraint::Length(2));
    Text::from(vec![
        Line::from(message).fg(theme.text_primary),
        Line::from(hint).fg(theme.text_muted_lit),
    ])
    .centered()
    .render(area, buf);
}

fn surface(state: &UiState, theme: &DisplayTheme) -> Color {
    match state.layout {
        LayoutStyle::Traditional => theme.bg,
        LayoutStyle::Minimal => theme.bg_global,
    }
}
