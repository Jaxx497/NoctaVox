use super::{fade_color, fade_into, interpolate_color};
use crate::config::CURSOR;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
};
use std::{f32::consts::PI, sync::LazyLock, time::Instant};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

const PEAK: f32 = 0.8;
const FADE: [f32; 4] = [0.80, 0.65, 0.40, 0.0];
const FADE_SHARE: f32 = 0.2;

pub struct Sweep {
    pub sweep_seconds: f32,
    pub cycle_seconds: f32,
    pub half_width: f32,
    pub pad: f32,
}

impl Sweep {
    pub const TEXT: Self = Self {
        sweep_seconds: 2.0,
        cycle_seconds: 7.0,
        half_width: 10.0,
        pad: 10.0,
    };

    pub fn phase(&self, time: f32) -> Option<f32> {
        let cycle_pos = time.rem_euclid(self.cycle_seconds);
        (cycle_pos <= self.sweep_seconds).then_some(cycle_pos / self.sweep_seconds)
    }

    pub fn center(&self, phase: f32, width: f32) -> f32 {
        phase * (width + self.pad * 2.0) - self.pad
    }

    pub fn intensity(&self, offset_from_center: f32) -> f32 {
        let dist = offset_from_center.abs();
        match dist < self.half_width {
            true => 0.5 * (1.0 + (PI * dist / self.half_width).cos()),
            false => 0.0,
        }
    }
}

pub struct Bar {
    pub sweep: Sweep,
    pub glow: f32,
    pub gradient: f32,
}

impl Bar {
    pub const SELECTION: Self = Self {
        sweep: Sweep {
            sweep_seconds: 2.0,
            cycle_seconds: 7.0,
            half_width: 18.0,
            pad: 10.0,
        },
        glow: 0.88,
        gradient: 0.23,
    };

    pub fn paint(&self, buf: &mut Buffer, area: Rect, from: Color, to: Color, time: Option<f32>) {
        if area.is_empty() {
            return;
        }

        let span = area.width.saturating_sub(1).max(1) as f32;

        let center = time
            .and_then(|t| self.sweep.phase(t))
            .map(|phase| self.sweep.center(phase, area.width as f32));

        for x in area.left()..area.right() {
            let offset = (x - area.left()) as f32;
            let mut color = interpolate_color(from, to, offset / span);

            if let Some(center) = center {
                let intensity = self.sweep.intensity(offset - center);
                if intensity > 0.0 {
                    color =
                        interpolate_color(color, fade_color(false, color, self.glow), intensity);
                }
            }

            for y in area.top()..area.bottom() {
                buf[(x, y)].set_bg(color);
            }
        }
    }
}

pub fn animation_time() -> f32 {
    static START: LazyLock<Instant> = LazyLock::new(Instant::now);
    START.elapsed().as_secs_f32()
}

pub fn shimmer_line<'a>(mut line: Line<'a>, is_dark: bool, time: f32) -> Line<'a> {
    let Some(phase) = Sweep::TEXT.phase(time) else {
        return line; // resting, which is where most frames land
    };

    let total: usize = line.spans.iter().map(|s| s.content.width()).sum();
    if total == 0 {
        return line;
    }

    let center = Sweep::TEXT.center(phase, total as f32);
    let band_start = center - Sweep::TEXT.half_width;
    let band_end = center + Sweep::TEXT.half_width;

    let mut out = Vec::with_capacity(line.spans.len() + 8);
    let mut idx = 0.0;

    for span in std::mem::take(&mut line.spans) {
        let width = span.content.width() as f32;

        let base = match span.style.fg.or(line.style.fg) {
            Some(fg) if idx + width > band_start && idx < band_end => fg,
            _ => {
                idx += width;
                out.push(span);
                continue;
            }
        };

        let mut buffer = String::new();
        let mut current = base;

        for ch in span.content.chars() {
            let w = UnicodeWidthChar::width(ch).unwrap_or(0);

            if w > 0 {
                let intensity = Sweep::TEXT.intensity(idx - center);
                let color = fade_color(!is_dark, base, 1.0 - intensity * PEAK);

                if color != current && !buffer.is_empty() {
                    out.push(Span::styled(
                        std::mem::take(&mut buffer),
                        span.style.fg(current),
                    ));
                }

                current = color;
                idx += w as f32;
            }

            buffer.push(ch);
        }

        if !buffer.is_empty() {
            out.push(Span::styled(buffer, span.style.fg(current)));
        }
    }

    line.spans = out;
    line
}

pub fn paint_cursor(
    buf: &mut Buffer,
    bar: Rect,
    from: Color,
    to: Color,
    mark: Color,
    shimmer: bool,
) {
    let bar = bar.intersection(buf.area);
    if bar.is_empty() {
        return;
    }
    Bar::SELECTION.paint(buf, bar, from, to, shimmer.then(animation_time));
    for y in bar.top()..bar.bottom() {
        buf[(bar.x, y)].set_symbol(CURSOR).set_fg(mark);
    }
}

pub fn paint_rail(buf: &mut Buffer, rail: Rect, color: Color) {
    for pos in rail.intersection(buf.area).positions() {
        buf[pos].set_symbol(CURSOR).set_fg(color);
    }
}

pub fn fade_area(buf: &mut Buffer, area: Rect, bg: Color, t: f32) {
    for pos in area.intersection(buf.area).positions() {
        let fg = buf[pos].fg;
        buf[pos].set_fg(interpolate_color(fg, bg, t));
    }
}

pub fn fade_edges(buf: &mut Buffer, inner: Rect, bg: Color, above: bool, below: bool) {
    // Short lists start further along the fade, so it eases off as they shrink.
    let last = FADE.len() - 1;
    let start = last as f32 - (inner.height as f32 * FADE_SHARE).min(last as f32);
    for i in 0..(last as f32 - start).ceil() as u16 {
        let at = start + i as f32;
        let from = FADE[at as usize];
        let t = from + (FADE[(at as usize + 1).min(last)] - from) * at.fract();
        let rows = [(above, inner.top() + i), (below, inner.bottom() - 1 - i)];
        for (_, y) in rows.into_iter().filter(|(on, _)| *on) {
            fade_area(
                buf,
                Rect {
                    y,
                    height: 1,
                    ..inner
                },
                bg,
                t,
            );
        }
    }
}

const FADE_CELLS: usize = 4;

/// Cuts a name to the room it has, with its last few cells fading out.
pub fn fade_out(name: Span<'static>, room: usize, bg: Color, is_dark: bool) -> Vec<Span<'static>> {
    fade_out_spans(vec![name], room, bg, is_dark)
}

pub fn fade_out_spans(
    name: Vec<Span<'static>>,
    room: usize,
    bg: Color,
    is_dark: bool,
) -> Vec<Span<'static>> {
    if name.iter().map(Span::width).sum::<usize>() <= room {
        return name;
    }
    let steps = FADE_CELLS.min(room / 2);
    let mut spans = Vec::new();
    let mut used = 0;

    let chars = (name.iter()).flat_map(|s| s.content.chars().map(|ch| (ch, s.style)));
    for (ch, style) in chars {
        used += UnicodeWidthChar::width(ch).unwrap_or(0);
        if used > room {
            break;
        }
        let style = match (used + steps).saturating_sub(room) {
            0 => style,
            step => {
                let strength = 1.0 - step as f32 / (steps + 1) as f32;
                style.fg(fade_into(bg, is_dark, style.fg.unwrap_or_default(), strength))
            }
        };
        push_char(&mut spans, ch, style);
    }
    spans
}

pub fn push_char(spans: &mut Vec<Span<'static>>, ch: char, style: Style) {
    match spans.last_mut() {
        Some(span) if span.style == style => span.content.to_mut().push(ch),
        _ => spans.push(Span::styled(ch.to_string(), style)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Stylize;

    #[test]
    fn fade_out_fits_the_room() {
        for name in ["Strawberry Switchblade", "東京事変 大発見", "a", ""] {
            for room in 0..30 {
                let name = Span::raw(name).fg(Color::Rgb(200, 200, 200));
                let full = name.width();
                let cut: usize = fade_out(name, room, Color::Rgb(0, 0, 0), true)
                    .iter()
                    .map(|s| s.width())
                    .sum();
                assert!(cut <= room && cut + 1 >= full.min(room));
            }
        }
    }
}
