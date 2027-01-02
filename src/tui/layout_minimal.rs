use crate::{
    tui::widgets::{BreadCrumbs, section_lines},
    ui::{Mode, Pane, UiState},
    visualization::ProgressDisplay,
};
use ratatui::layout::{Constraint, Layout, Rect};

pub struct LayoutMinimal {
    pub search_bar: Rect,
    pub bread_crumbs: Rect,
    pub content: Rect,
    pub wave: Rect,
    pub song: Rect,
}

const MIN_WINDOW_WIDTH: u16 = 56;
const MAX_WINDOW_WIDTH: u16 = 90;
const TALL: u16 = 40;
const ROOMY: u16 = 28;
const SHORT: u16 = 21;
const HEADER_MAX: u16 = 6;
const SHORT_LIST_MAX: u16 = 13;

impl LayoutMinimal {
    pub fn new(area: Rect, state: &mut UiState) -> Self {
        let h = area.height;
        let widget_pad = (h >= 19) as u16 + state.borders_enabled() as u16;

        let searching = matches!(state.get_mode(), Mode::Search);
        let search_height = match (searching, state.borders_enabled()) {
            (false, _) => 0,
            (true, true) => 1,
            (true, false) => 2,
        };

        let wave_max = (h.saturating_sub(8) / 4).clamp(1, if h > TALL { 5 } else { 4 });
        let wave_gap = (h >= 23) as u16;
        let height_with = |wave: u16| wave + wave_gap + 1 + 1;

        let tallest_widget = height_with(wave_max);
        let (wave_h, widget_h) = match (state.metrics.is_active(), state.viz.get_progress_display())
        {
            (false, _) => (0, (h * 7 / 100).max(1)),
            (true, ProgressDisplay::ProgressBar) => (1, height_with(1)),
            _ => (wave_max, tallest_widget),
        };

        let main_area = {
            let width = (area.width * 3 / 5)
                .clamp(MIN_WINDOW_WIDTH, MAX_WINDOW_WIDTH)
                .max(area.width / 2)
                .min(area.width.saturating_sub(4));
            area.centered_horizontally(Constraint::Length(width))
        };

        let item_count = match (state.get_pane(), &state.popup.cached) {
            (Pane::SideBar, _) | (Pane::Popup, Pane::SideBar) => state.sidebar_line_count(),
            _ => match state.get_legal_songs().len() {
                0 => h as usize,
                n => n + section_lines(state) + searching as usize, // the open row's album
            },
        };

        let upper_pad = (h.saturating_sub(12) / 5).min(h * 15 / 100);

        let [_upper_pad, middle, widget] = Layout::vertical([
            Constraint::Length(upper_pad),
            Constraint::Fill(1),
            Constraint::Length(widget_h),
        ])
        .areas(main_area);

        let room = middle.height.saturating_sub(widget_pad);
        // The top is placed as if the tallest widget were showing, so it never moves.
        let steady_room = h.saturating_sub(upper_pad + widget_pad + tallest_widget);
        let wanted = (item_count + 2).min(u16::MAX as usize / 2) as u16 + search_height;
        // The header gives up its rows one at a time, and the title folds when it no longer fits.
        let header = match (searching, BreadCrumbs::height(state)) {
            (true, _) => 1 + (h >= SHORT) as u16,
            (false, 1) => 1,
            (false, full) if h >= ROOMY => {
                steady_room.saturating_sub(wanted).clamp(full, HEADER_MAX)
            }
            _ => {
                let list = wanted.min(SHORT_LIST_MAX - 2 * state.borders_enabled() as u16);
                steady_room.saturating_sub(list).clamp(1, HEADER_MAX)
            }
        };

        let block_h = wanted.min(room.saturating_sub(header));

        let [bread_crumbs, upper_block, _gap] = Layout::vertical([
            Constraint::Length(header),
            Constraint::Length(block_h),
            Constraint::Min(widget_pad),
        ])
        .areas(middle);

        let [search_bar, song_window] =
            Layout::vertical([Constraint::Length(search_height), Constraint::Fill(1)])
                .areas(upper_block);

        let [wave, _, song] = widget.layout(&Layout::vertical([
            Constraint::Length(wave_h),
            Constraint::Length(wave_gap),
            Constraint::Length((wave_h > 0) as u16),
        ]));

        LayoutMinimal {
            search_bar,
            bread_crumbs,
            content: song_window,
            wave,
            song,
        }
    }
}
