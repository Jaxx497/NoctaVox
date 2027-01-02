mod color_utils;
mod display_theme;
mod effects;
mod gradients;
mod import;
mod parsed;
mod theme_config;
mod theme_manager;
mod theme_utils;

pub(crate) use color_utils::interpolate_color;
pub use color_utils::{SHARP_FACTOR, fade_color, fade_into};
pub use display_theme::DisplayTheme;
pub use effects::{
    Bar, Sweep, animation_time, fade_area, fade_edges, fade_out, fade_out_spans, paint_cursor,
    paint_rail, push_char, shimmer_line,
};
pub use gradients::{InactiveGradient, ProgressGradient};
pub use import::{ProgressGradientRaw, ThemeImport};
pub use parsed::*;
pub use theme_config::{ThemeConfig, ThemeIcons};
pub use theme_manager::ThemeManager;

use ratatui::style::Color;

const BAR_SYMBOL_PLAYED: &str = "━";
const BAR_SYMBOL_UNPLAYED: &str = "─";
const NONWAVEFORM_SPEED: f32 = 0.0;
const WAVEFORM_SPEED: f32 = 4.0;
const SPECTRUM_MIRROR: bool = false;
const SPECTRUM_DECAY: f32 = 0.85;

const DARK_WHITE: Color = Color::Rgb(210, 210, 213);
const MID_GRAY: Color = Color::Rgb(100, 100, 103);
const DARK_GRAY: Color = Color::Rgb(25, 25, 28);
const DARK_GRAY_FADED: Color = Color::Rgb(15, 15, 18);
const GOOD_RED: Color = Color::Rgb(255, 70, 70);
const GOOD_RED_DARK: Color = Color::Rgb(180, 30, 30);
const GOLD: Color = Color::Rgb(220, 220, 100);
const GOLD_FADED: Color = Color::Rgb(130, 130, 60);
