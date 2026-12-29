use crate::theme::{
    ParsedBar, ParsedOscillo, ParsedSpectrum, ParsedWaveform, fade_color, interpolate_color,
};
use ratatui::{
    style::Color,
    symbols::Marker,
    widgets::{BorderType, Borders},
};

pub struct DisplayTheme {
    pub dark: bool,
    pub bg: Color,
    pub bg_global: Color,
    pub bg_error: Color,

    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub text_selected: Color,

    pub accent: Color,

    pub border: Color,
    pub border_display: Borders,
    pub border_type: BorderType,

    pub progress_style: Marker,

    pub progress_bar: ParsedBar,
    pub waveform: ParsedWaveform,
    pub spectrum: ParsedSpectrum,
    pub oscilloscope: ParsedOscillo,
}

impl DisplayTheme {
    pub fn has_borders(&self) -> bool {
        self.border_display != Borders::NONE
    }

    /// `text_secondary` mixed with grey text. Only fading it washes out on light themes.
    pub fn text_quiet(&self) -> Color {
        match interpolate_color(self.bg, self.text_primary, 0.5) {
            grey @ Color::Rgb(..) => interpolate_color(grey, self.text_secondary, 0.5),
            _ => fade_color(self.dark, self.text_secondary, 0.8), // transparent background
        }
    }

    /// `text_muted` on the cursor's row.
    pub fn text_muted_lit(&self) -> Color {
        interpolate_color(self.bg, self.text_primary, 0.65)
    }

    pub fn text_faded(&self) -> Color {
        interpolate_color(self.bg, self.text_primary, 0.72)
    }

    pub fn marked(&self) -> Color {
        match self.accent {
            Color::Reset => self.text_selected,
            _ => self.text_primary,
        }
    }

    pub fn marked_bg(&self) -> Color {
        interpolate_color(self.bg, self.accent, 0.12)
    }

    pub fn rail(&self) -> Color {
        match self.accent {
            Color::Reset => self.text_muted,
            accent => interpolate_color(self.bg_global, accent, 0.35),
        }
    }

    pub fn cursor_bg(&self) -> Color {
        interpolate_color(self.bg, self.accent, 0.22)
    }

    pub fn cursor_preview_bg(&self) -> Color {
        interpolate_color(self.bg, self.accent, 0.10)
    }

    pub fn cursor_on_marked_bg(&self) -> Color {
        interpolate_color(self.bg, self.accent, 0.36)
    }
}
