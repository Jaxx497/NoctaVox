use crate::ui_state::UiState;
use ratatui::{
    layout::Rect,
    style::Stylize,
    widgets::{Block, LineGauge, StatefulWidget, Widget},
};

pub struct ProgressBar;

impl StatefulWidget for ProgressBar {
    type State = UiState;
    fn render(
        self,
        area: ratatui::prelude::Rect,
        buf: &mut ratatui::prelude::Buffer,
        state: &mut Self::State,
    ) {
        let theme = state.theme.get_display_theme(true);

        let elapsed = state.metrics.position().as_secs_f32();
        let duration = state.metrics.duration().as_secs_f32();

        // Prevent crash
        let ratio = (elapsed / duration).min(0.9999);

        let pos = if theme.progress_bar.speed == 0.0 {
            0.0
        } else {
            ratio
        };

        let fg = theme
            .progress_bar
            .active_color
            .color_at(pos, elapsed, theme.progress_bar.speed);
        let bg = theme.progress_bar.inactive_color.color_at(
            ratio,
            elapsed,
            theme.progress_bar.speed,
            theme.bg_global,
            theme.dark,
            super::DEFAULT_AMP,
            &theme.progress_bar.active_color,
        );

        // The gauge leaves a cell for its empty label.
        let shift = area.x.min(1);
        let area = Rect {
            x: area.x - shift,
            width: area.width + shift,
            y: area.y + area.height.saturating_sub(1) / 2,
            height: 1,
        };

        let guage = LineGauge::default()
            .block(Block::new().bg(theme.bg_global))
            .filled_style(fg)
            .unfilled_style(bg)
            .filled_symbol(&theme.progress_bar.played_symbol)
            .unfilled_symbol(&theme.progress_bar.unplayed_symbol)
            .label("")
            .ratio(ratio as f64);

        guage.render(area, buf);
    }
}
