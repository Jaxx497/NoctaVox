use crate::{
    ui_state::{Mode, UiState},
    visualization::ProgressDisplay,
};
use ratatui::layout::{Constraint, Layout, Rect};

const ROOMY: u16 = 30;
const TALL: u16 = 36;

pub struct LayoutTraditional {
    pub sidebar: Rect,
    pub search_bar: Rect,
    pub song_window: Rect,
    pub widget: Rect,
}

impl LayoutTraditional {
    pub fn new(area: Rect, state: &mut UiState) -> Self {
        // Three rows of text beside the wave, a gap above and one below if there's room.
        // Tall windows get a bigger wave, but the bar is one row at any size.
        let bar = matches!(
            state.viz.get_progress_display(),
            ProgressDisplay::ProgressBar
        );
        let prog_height = match state.metrics.is_active() {
            false => 0,
            true if area.height < ROOMY => 4,
            true if area.height < TALL || bar => 5,
            true => 7,
        };

        let search_height = match state.get_mode() == Mode::Search {
            true => 3,
            false => 0,
        };

        let [upper_block, widget] =
            Layout::vertical([Constraint::Min(8), Constraint::Length(prog_height)]).areas(area);

        let [sidebar, upper_block] = Layout::horizontal([
            Constraint::Percentage(state.nav.sidebar.width),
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
