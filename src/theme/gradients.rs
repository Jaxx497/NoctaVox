use anyhow::Result;
use ratatui::style::Color;
use std::sync::Arc;

use crate::theme::{
    ProgressGradientRaw, color_utils::get_gradient_color, fade_into, theme_utils::parse_color,
};

#[derive(Clone)]
pub enum ProgressGradient {
    Static(Color),
    Gradient(Arc<[Color]>),
}

#[derive(Clone)]
pub enum InactiveGradient {
    Dimmed,
    Still,
    Static(Color),
    Gradient(Arc<[Color]>),
}

impl ProgressGradient {
    pub(super) fn from_raw(raw: &ProgressGradientRaw) -> Result<ProgressGradient> {
        match raw {
            ProgressGradientRaw::Single(c) => Ok(ProgressGradient::Static(parse_color(c)?)),
            ProgressGradientRaw::Gradient(colors) => {
                if colors.len() == 1 {
                    return Ok(ProgressGradient::Static(parse_color(&colors[0])?));
                }

                let gradient = colors
                    .iter()
                    .map(|c| parse_color(c))
                    .collect::<Result<Vec<Color>>>()?;

                Ok(ProgressGradient::Gradient(gradient.into()))
            }
        }
    }

    pub fn color_at(&self, position: f32, time: f32, speed: f32) -> Color {
        match &self {
            ProgressGradient::Static(c) => *c,
            ProgressGradient::Gradient(g) => get_gradient_color(g, position, time * speed),
        }
    }
}

impl InactiveGradient {
    pub(super) fn from_raw(raw: &ProgressGradientRaw) -> Result<InactiveGradient> {
        match raw {
            ProgressGradientRaw::Single(s) if s.to_lowercase().as_str() == "dimmed" => {
                Ok(InactiveGradient::Dimmed)
            }
            ProgressGradientRaw::Single(s) if s.to_lowercase().as_str() == "still" => {
                Ok(InactiveGradient::Still)
            }
            ProgressGradientRaw::Single(s) => {
                let color = parse_color(s)?;
                Ok(InactiveGradient::Static(color))
            }
            ProgressGradientRaw::Gradient(colors) => {
                let gradient = colors
                    .iter()
                    .map(|c| parse_color(c))
                    .collect::<Result<Vec<Color>>>()?;

                Ok(InactiveGradient::Gradient(gradient.into()))
            }
        }
    }

    pub fn color_at(
        &self,
        position: f32,
        time: f32,
        speed: f32,
        bg: Color,
        dark: bool,
        amp: f32,
        played: &ProgressGradient,
    ) -> Color {
        match self {
            InactiveGradient::Static(c) => *c,
            InactiveGradient::Gradient(g) => get_gradient_color(g, position, time * speed),
            InactiveGradient::Dimmed => {
                let brightness = match played {
                    ProgressGradient::Static(_) => 0.3,
                    ProgressGradient::Gradient(g) if g.len() == 1 => 0.3,
                    _ => 0.18 + (amp * 0.28),
                };
                fade_into(bg, dark, played.color_at(position, time, speed), brightness)
            }
            InactiveGradient::Still => {
                let brightness = match played {
                    ProgressGradient::Static(_) => 0.3,
                    ProgressGradient::Gradient(g) if g.len() == 1 => 0.3,
                    _ => 0.18 + (amp * 0.28),
                };
                fade_into(bg, dark, played.color_at(position, 0.0, speed), brightness)
            }
        }
    }
}
