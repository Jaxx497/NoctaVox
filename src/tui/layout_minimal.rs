use crate::{
    tui::widgets::BreadCrumbs,
    ui_state::{Mode, Pane, UiState},
    visualization::ProgressDisplay,
};
use ratatui::layout::{Constraint, Layout, Rect};

pub struct LayoutMinimal {
    pub search_bar: Rect,
    pub bread_crumbs: Rect,
    pub content: Rect,
    pub widget: Rect,
}

const MIN_WINDOW_WIDTH: u16 = 64;
const MAX_WINDOW_WIDTH: u16 = 100;
const WIDGET_PERCENTAGE: f32 = 0.10;
const WIDGET_MIN_HEIGHT: u16 = 3;
const ROOMY: u16 = 28;
const SEARCH_ROOMY: u16 = 20;

impl LayoutMinimal {
    pub fn new(area: Rect, state: &mut UiState) -> Self {
        let is_progress_display = state.metrics.is_active();
        let widget_pad = (area.height >= ROOMY) as u16 + state.borders_enabled() as u16;

        let searching = matches!(state.get_mode(), Mode::Search);
        let search_height = match (searching, state.borders_enabled()) {
            (false, _) => 0,
            (true, true) => 1,
            (true, false) => 2,
        };

        let widget_h = match is_progress_display {
            false => 0,
            true => match state.viz.get_progress_display() {
                ProgressDisplay::ProgressBar => WIDGET_MIN_HEIGHT,
                _ => {
                    ((area.height as f32 * WIDGET_PERCENTAGE).ceil() as u16).max(WIDGET_MIN_HEIGHT)
                }
            },
        };

        let main_area = {
            let width = (area.width / 3 * 2)
                .clamp(MIN_WINDOW_WIDTH, MAX_WINDOW_WIDTH)
                .max(area.width / 2)
                .min(area.width.saturating_sub(4));
            area.centered_horizontally(Constraint::Length(width))
        };

        let item_count = match (state.get_pane(), &state.popup.cached) {
            (Pane::SideBar, _) | (Pane::Popup, Pane::SideBar) => state.sidebar_line_count(),
            _ if searching => match state.get_legal_songs().len() {
                0 => area.height as usize,
                n => n + 1, // the open row's album
            },
            _ => state.get_legal_songs().len(),
        };

        let upper_pad = (area.height.saturating_sub(11) / 5).min(area.height * 15 / 100);

        let widget_per = match (state.metrics.is_active(), state.viz.get_progress_display()) {
            (false, _) => 7,
            (true, ProgressDisplay::ProgressBar) => 7,
            _ => 10,
        };

        let [_upper_pad, middle, _bottom_pad] = Layout::vertical([
            Constraint::Length(upper_pad),
            Constraint::Fill(1),
            Constraint::Percentage(widget_per),
        ])
        .areas(main_area);

        let room = middle.height.saturating_sub(widget_pad + widget_h);
        let wanted = (item_count + 2).min(u16::MAX as usize / 2) as u16 + search_height;
        let full = BreadCrumbs::height(state);
        let bc = match searching {
            true => 1 + (area.height >= SEARCH_ROOMY) as u16,
            false if area.height >= ROOMY || full + wanted <= room => full,
            false => 1,
        };

        let available = room.saturating_sub(bc);
        let block_h = wanted.min(available);
        let lead = match searching {
            true => 0,
            false => (available - block_h) / 3,
        };

        let [bread_crumbs, upper_block, _gap, widget_spacing] = Layout::vertical([
            Constraint::Length(bc + lead),
            Constraint::Length(block_h),
            Constraint::Min(widget_pad),
            Constraint::Length(widget_h),
        ])
        .areas(middle);

        let [search_bar, song_window] =
            Layout::vertical([Constraint::Length(search_height), Constraint::Fill(1)])
                .areas(upper_block);

        LayoutMinimal {
            search_bar,
            bread_crumbs,
            content: song_window,
            widget: widget_spacing,
        }
    }
}
