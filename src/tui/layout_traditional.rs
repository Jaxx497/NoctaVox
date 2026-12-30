use crate::{
    ui_state::{Mode, UiState},
    visualization::ProgressDisplay,
};
use ratatui::layout::{Constraint, Layout, Rect};

pub const TRADITIONAL_MIN_HEIGHT: u16 = 24;
pub const TRADITIONAL_MIN_WIDTH: u16 = 70;
const SIDEBAR_MIN: u16 = 20;
const TALL: u16 = 36;
const STRIP: u16 = 5;
const TALL_STRIP: u16 = 7;

pub struct LayoutTraditional {
    pub sidebar: Rect,
    pub search_bar: Rect,
    pub song_window: Rect,
    pub widget: Rect,
}

impl LayoutTraditional {
    pub fn new(area: Rect, state: &mut UiState) -> Self {
        // Tall windows get a bigger wave, but the bar is one row at any size.
        let bar = matches!(
            state.viz.get_progress_display(),
            ProgressDisplay::ProgressBar
        );
        let prog_height = match state.metrics.is_active() {
            false => 0,
            true if bar => STRIP,
            // One row at a time, so the lists don't grow as the window shrinks.
            true => (area.height + TALL_STRIP)
                .saturating_sub(TALL)
                .clamp(STRIP, TALL_STRIP),
        };

        let search_height = match state.get_mode() == Mode::Search {
            true => 3,
            false => 0,
        };

        let [upper_block, widget] =
            Layout::vertical([Constraint::Min(8), Constraint::Length(prog_height)]).areas(area);

        let min_width = (SIDEBAR_MIN * 100).div_ceil(area.width.max(1)).min(49);
        state.nav.sidebar.min_width = min_width;

        let [sidebar, upper_block] = Layout::horizontal([
            Constraint::Percentage(state.nav.sidebar.width.max(min_width)),
            Constraint::Fill(1),
        ])
        .areas(upper_block);

        let [search_bar, song_window] =
            Layout::vertical([Constraint::Length(search_height), Constraint::Fill(100)])
                .areas(upper_block);

        LayoutTraditional {
            sidebar,
            search_bar,
            song_window,
            widget,
        }
    }
}
