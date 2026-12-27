use crate::ui_state::{LayoutStyle, UiState};
use ratatui::{
    layout::Rect,
    style::Stylize,
    widgets::{Block, LineGauge, Padding, StatefulWidget, Widget},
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
            theme.dark,
            super::DEFAULT_AMP,
            &theme.progress_bar.active_color,
        );

        let (x_pad, y_pad) = match (state.is_fullscreen(), &state.layout) {
            (false, LayoutStyle::Minimal) => (0, 0),
            _ => (9, (area.height.saturating_sub(1) / 2)),
        };

        let shift = if x_pad == 0 { area.x.min(1) } else { 0 };
        let area = Rect {
            x: area.x - shift,
            width: area.width + shift,
            ..area
        };

        let guage = LineGauge::default()
            .block(Block::new().bg(theme.bg_global).padding(Padding {
                left: x_pad,
                right: x_pad,
                top: y_pad,
                bottom: 0,
            }))
            .filled_style(fg)
            .unfilled_style(bg)
            .filled_symbol(&theme.progress_bar.played_symbol)
            .unfilled_symbol(&theme.progress_bar.unplayed_symbol)
            .label("")
            .ratio(ratio as f64);

        guage.render(area, buf);
    }
}
