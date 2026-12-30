use super::Progress;
use crate::{
    DurationStyle, get_readable_duration,
    library::{RefreshStage, SimpleSong, SongInfo},
    theme::{DisplayTheme, fade_out, shimmer_line},
    truncate_at_last_space,
    ui_state::{Flash, LayoutStyle, UiState},
    visualization::ProgressDisplay,
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{StatefulWidget, Widget},
};
use std::{sync::Arc, time::Duration};
use unicode_width::UnicodeWidthStr;

const NEXT_SOON: Duration = Duration::from_secs(10);

// Traditional
const MARGIN_LEFT: u16 = 4;
const MARGIN_RIGHT: u16 = 3;
const INFO_MIN: u16 = 16;
const WIDE: u16 = 100;
const WAVE_MIN: u16 = 16;
const SIDE_MAX: u16 = 24;
const ROWS: u16 = 3;

// Fullscreen
const FULL_COMPACT: u16 = 14;
const FULL_ROOMY: u16 = 18;
const FULL_WAVE_WIDTH: u16 = 50;
const FULL_WAVE_MIN: u16 = 12;
const FULL_WAVE_MAX: u16 = 20;
const NEXT_MIN: usize = 16;

fn row(area: Rect, i: u16) -> Rect {
    Rect {
        y: area.y + i,
        height: 1,
        ..area
    }
    .intersection(area)
}

/// Song info on the left, the timer and what's next on the right.
pub fn render_traditional(area: Rect, buf: &mut Buffer, state: &mut UiState) {
    let Some(song) = state.get_now_playing().cloned() else {
        return;
    };

    let body = Rect {
        y: area.y + area.height.saturating_sub(ROWS).div_ceil(2),
        height: ROWS,
        ..area
    }
    .intersection(area);

    let theme = state.theme.get_display_theme(true);
    let elapsed = state.metrics.position().as_secs_f32();
    let gap = if area.width >= WIDE { 4 } else { 2 };
    // Narrow windows give the wave its share before the text.
    let room = (area.width).saturating_sub(MARGIN_LEFT + MARGIN_RIGHT + gap * 2);
    let limit = (room.saturating_sub(area.width * 3 / 10) / 2)
        .max(INFO_MIN)
        .min(room.saturating_sub(WAVE_MIN) / 2);

    // Each side is as wide as its text, so the gaps beside the wave match.
    let info_max = SIDE_MAX.min(limit);
    let width = info_max as usize;
    let mut lines = title_lines(theme, &song, width);
    lines.push(name_line(
        theme,
        song.get_artist().to_string().fg(theme.text_secondary),
        width,
    ));
    lines.push(name_line(
        theme,
        song.get_album().to_string().fg(theme.text_muted_lit),
        width,
    ));
    lines.truncate(ROWS as usize);
    let text_w = lines.iter().map(|l| l.width()).max().unwrap_or(0) as u16;
    let info_w = text_w.max(INFO_MIN).min(info_max);

    // Room for the longest the timer gets, and the pause and repeat icons.
    let total = get_readable_duration(state.metrics.duration(), DurationStyle::Compact);
    let next = next_title(state, theme, SIDE_MAX.min(limit) as usize);
    let label = &state.theme.icons().upcoming;
    let next_w = (next.as_ref()).map_or(0, |l| l.width().max(label.width()));
    let status_w = (total.width() * 2 + 7).max(next_w) as u16;
    let status_w = status_w.min(SIDE_MAX).min(limit);

    let info = Rect {
        x: area.x + MARGIN_LEFT,
        width: info_w,
        ..body
    }
    .intersection(area);
    let status = Rect {
        x: area.right().saturating_sub(MARGIN_RIGHT + status_w),
        width: status_w,
        ..body
    }
    .intersection(area);
    let wave_x = info.right() + gap;
    // Always odd, so it centers on the text.
    let wave_h = area.height.saturating_sub(3) | 1;
    let wave = Rect {
        x: wave_x,
        y: body.y - (wave_h - ROWS) / 2,
        width: status.x.saturating_sub(wave_x + gap),
        height: wave_h,
    }
    .intersection(area);

    for (i, line) in lines.into_iter().enumerate() {
        shimmer_line(line, theme.dark, elapsed).render(row(info, i as u16), buf);
    }

    let width = status_w as usize;
    let mut timer = timer(state, theme, width);
    let icons = state.theme.icons();
    let paused = (state.metrics.is_paused()).then(|| icons.paused.fg(theme.text_primary));
    let repeat = (state.playback.repeat_is_enabled()).then(|| icons.repeat.fg(theme.accent));
    for icon in [paused, repeat].into_iter().flatten() {
        if timer.width() + icon.width() < width {
            timer.spans.splice(0..0, [icon, " ".into()]);
        }
    }
    let timer_row = next.is_none() as u16;
    timer.right_aligned().render(row(status, timer_row), buf);

    if let Some(message) = message(state, theme, width).or_else(|| selected(state, theme, width)) {
        message.right_aligned().render(row(status, 2), buf);
    } else if let Some(next) = next {
        name_line(theme, label.to_string().fg(theme.text_muted), width)
            .right_aligned()
            .render(row(status, 1), buf);
        next.right_aligned().render(row(status, 2), buf);
    }

    Progress.render(wave, buf, state);
}

/// The song under the wave. What's next takes its place near the end.
pub fn render_minimal(wave: Rect, song: Rect, buf: &mut Buffer, state: &mut UiState) {
    if wave.is_empty() {
        return;
    }
    Progress.render(wave, buf, state);

    let theme = state.theme.get_display_theme(true);
    let queued = match state.playback.queue_len() {
        0 => Line::default(),
        n => Line::from(format!("{} {n}", state.theme.icons().queued)).fg(theme.text_muted),
    };
    let selected = selected(state, theme, song.width as usize / 4).unwrap_or_default();
    // The same room on both sides keeps the song centred.
    let widest = queued.width().max(selected.width());
    let side = widest + 2 * (widest > 0) as usize;
    let width = (song.width as usize).saturating_sub(side * 2);
    let left = (state.metrics.duration()).saturating_sub(state.metrics.position());

    let line = message(state, theme, width)
        .or_else(|| match left < NEXT_SOON {
            true => next_line(state, theme, width),
            false => None,
        })
        .or_else(|| song_line(state, theme, width, true));
    queued.right_aligned().render(song, buf);
    selected.render(song, buf);
    if let Some(line) = line {
        let area = song.centered_horizontally(Constraint::Length(line.width() as u16));
        line.render(area, buf);
    }
}

pub fn render_fullscreen(area: Rect, buf: &mut Buffer, state: &mut UiState) {
    let Some(song) = state.get_now_playing().cloned() else {
        render_status(area, buf, state);
        return;
    };

    let display = state.viz.get_progress_display();
    let is_bar = matches!(display, ProgressDisplay::ProgressBar);
    let mirrored = state.theme.get_display_theme(true).spectrum.mirror;
    // A flat spectrum stands on its bottom row, right on top of the timer.
    let flat = matches!(display, ProgressDisplay::Spectrum) && !mirrored;
    let foot = (flat && area.height >= 10) as u16;
    let compact = area.height < FULL_COMPACT;
    // Wide margins give way first, so the wave never grows as the window narrows.
    let wave_w = (area.width.saturating_sub(20))
        .max(FULL_WAVE_WIDTH)
        .min(area.width.saturating_sub(8));

    // The title block gives up rows only once the wave needs them.
    let head = match area.height {
        _ if compact => 1,
        ..FULL_ROOMY => 2,
        _ => 4,
    };
    let wave_h = match (is_bar, compact) {
        (true, true) => area.height.saturating_sub(5).clamp(1, 3),
        (true, false) => 3,
        (false, true) => (area.height.saturating_sub(5 + foot)).clamp(1, 6 - foot),
        (false, false) => {
            let max = (area.height / 2).min(wave_w / 6);
            // The rows a shorter title frees up stay empty.
            let room = area.height.max(FULL_ROOMY) - 10 - foot;
            (area.height - 6 - foot - head)
                .min(room)
                .min(max.clamp(FULL_WAVE_MIN, FULL_WAVE_MAX))
        }
    };

    let used = head + 1 + wave_h + foot + 1;
    let top = area.height.saturating_sub(used) / 2;
    let body = Rect {
        y: area.y + top,
        ..area
    }
    .intersection(area);

    let wave = Rect {
        x: area.x + (area.width - wave_w) / 2,
        y: body.y + head + 1,
        width: wave_w,
        height: wave_h,
    }
    .intersection(area);

    Progress.render(wave, buf, state);

    let theme = state.theme.get_display_theme(true);
    let elapsed = state.metrics.position().as_secs_f32();
    let width = area.width.saturating_sub(8) as usize;

    let mut put = |line: Line<'static>, y: u16| {
        shimmer_line(line, theme.dark, elapsed)
            .centered()
            .render(row(body, y), buf)
    };

    if compact {
        if let Some(line) = song_line(state, theme, width, false) {
            put(line, 0);
        }
    } else {
        let decorator = decorator(state);
        let sep = Span::from(format!(" {decorator} ")).fg(theme.text_muted);
        let artist = song.get_artist();
        let album = song.get_album();

        put(title_line(theme, &song, width), 0);
        if head == 2 {
            let artist = artist.to_string().fg(theme.text_secondary);
            let mut line = name_line(theme, artist, width / 2);
            let room = width.saturating_sub(line.width() + sep.width());
            if !album.is_empty() {
                line.push_span(sep);
                let album = album.to_string().fg(theme.text_muted_lit);
                line.extend(name_line(theme, album, room));
            }
            put(line, 1);
        } else {
            let year = song.year.filter(|y| *y != 0);
            let room = width.saturating_sub(sep.width() + 4);
            let album = album.to_string().fg(theme.text_muted_lit);
            let mut line = name_line(theme, album, room);
            if let Some(year) = year {
                line.push_span(sep);
                line.push_span(year.to_string().fg(theme.text_muted));
            }
            let artist = artist.to_string().fg(theme.text_secondary);
            put(name_line(theme, artist, width), 2);
            put(line, 3);
        }
    }

    let timer_y = head + 1 + wave_h + foot;
    let mut timer = timer(state, theme, width);
    let paused = format!(" {}", state.theme.icons().paused);
    let under_wave = Rect {
        x: wave.x,
        width: wave.width,
        ..row(body, timer_y)
    };
    let room = (wave.width as usize).saturating_sub(timer.width() + paused.width() + 3);
    let next = match room >= NEXT_MIN {
        true => next_and_more(state, theme, room),
        false => None,
    };

    if state.metrics.is_paused() {
        if next.is_none() {
            timer.spans.insert(0, " ".repeat(paused.width()).into()); // keeps the time centred
        }
        timer.push_span(paused.fg(theme.text_primary));
    }

    // The timer and what's next sit at either end of the wave.
    match (message(state, theme, width), next) {
        (Some(message), _) => message.centered().render(row(body, timer_y), buf),
        (None, Some(next)) => {
            next.right_aligned().render(under_wave, buf);
            timer.render(under_wave, buf);
        }
        (None, None) => timer.centered().render(row(body, timer_y), buf),
    }
}

/// Messages on the bottom row, for when nothing is playing.
pub fn render_status(area: Rect, buf: &mut Buffer, state: &UiState) {
    let theme = state.theme.get_display_theme(true);
    let width = area.width.saturating_sub(4) as usize;
    let mut row = row(area, area.height.saturating_sub(1));

    if let Some(mut line) = message(state, theme, width).or_else(|| selected(state, theme, width)) {
        if state.layout == LayoutStyle::Minimal {
            return line.centered().render(row, buf);
        }
        // Same corner as while playing. The spaces set it apart from a border.
        row.width = row.width.saturating_sub(2);
        line.spans.insert(0, " ".into());
        line.push_span(" ");
        line.right_aligned().render(row, buf);
    }
}

fn decorator(state: &UiState) -> &str {
    let icons = state.theme.icons();
    match state.playback.repeat_is_enabled() {
        true => &icons.repeat,
        false => &icons.decorator,
    }
}

fn name_line(theme: &DisplayTheme, name: Span<'static>, width: usize) -> Line<'static> {
    fade_out(name, width, theme.bg_global, theme.dark).into()
}

fn title_line(theme: &DisplayTheme, song: &Arc<SimpleSong>, width: usize) -> Line<'static> {
    let title = song.get_title().to_string();
    name_line(theme, title.fg(theme.text_primary).bold(), width)
}

/// Long titles wrap onto a second line.
fn title_lines(theme: &DisplayTheme, song: &Arc<SimpleSong>, width: usize) -> Vec<Line<'static>> {
    let title = song.get_title();
    let first = truncate_at_last_space(title, width);
    let rest = title[first.len()..].trim_start();

    let mut lines = vec![Line::from(first.fg(theme.text_primary).bold())];
    if !rest.is_empty() {
        let rest = rest.to_string().fg(theme.text_primary).bold();
        lines.push(name_line(theme, rest, width));
    }
    lines
}

/// Title and artist on one row.
fn song_line(
    state: &UiState,
    theme: &DisplayTheme,
    width: usize,
    show_paused: bool,
) -> Option<Line<'static>> {
    let song = state.get_now_playing()?;
    let (sep, sep_color) = match show_paused && state.metrics.is_paused() {
        true => (state.theme.icons().paused.as_ref(), theme.text_primary),
        false => (decorator(state), theme.text_muted),
    };
    let sep = format!(" {sep} ");

    let title = song.get_title().to_string().fg(theme.text_primary);
    let artist = song.get_artist().to_string().fg(theme.text_secondary);
    // The artist gets two fifths, or whatever the title leaves.
    let room = width.saturating_sub(sep.width());
    let artist = name_line(
        theme,
        artist,
        (width * 2 / 5).max(room.saturating_sub(title.width())),
    );
    let mut line = name_line(theme, title, room.saturating_sub(artist.width()));
    line.push_span(sep.fg(sep_color));
    line.extend(artist);
    let elapsed = state.metrics.position().as_secs_f32();
    Some(shimmer_line(line, theme.dark, elapsed))
}

fn timer(state: &UiState, theme: &DisplayTheme, width: usize) -> Line<'static> {
    let duration = state.metrics.duration();
    // Position runs slightly past the duration while the output ring plays
    // out the tail, so clamp rather than display an overshoot.
    let elapsed = state.metrics.position().min(duration);

    let elapsed = get_readable_duration(elapsed, DurationStyle::Compact);
    let total = get_readable_duration(duration, DurationStyle::Compact);
    let sep = " / ";

    if elapsed.width() + sep.width() + total.width() > width {
        return elapsed.fg(theme.text_primary).into();
    }
    Line::from_iter([
        elapsed.fg(theme.text_primary),
        sep.fg(theme.text_muted),
        total.fg(theme.text_muted),
    ])
}

/// The next song. Shimmers in the last few seconds of the current one.
fn next_title(state: &UiState, theme: &DisplayTheme, width: usize) -> Option<Line<'static>> {
    let title = state.playback.peek_queue()?.get_title();
    let line = name_line(theme, title.to_string().fg(theme.text_muted_lit), width);

    let elapsed = state.metrics.position();
    let left = state.metrics.duration().saturating_sub(elapsed);
    Some(
        match state.metrics.is_active() && left.as_secs_f32() < 5.0 {
            true => shimmer_line(line, theme.dark, elapsed.as_secs_f32()),
            false => line,
        },
    )
}

fn next_line(state: &UiState, theme: &DisplayTheme, width: usize) -> Option<Line<'static>> {
    let label = format!("{}  ", state.theme.icons().upcoming);
    let mut line = next_title(state, theme, width.saturating_sub(label.width()))?;
    line.spans.insert(0, label.fg(theme.text_muted));
    Some(line)
}

/// The next song, and how many follow it.
fn next_and_more(state: &UiState, theme: &DisplayTheme, width: usize) -> Option<Line<'static>> {
    let more = match state.playback.queue_len() {
        0 | 1 => String::new(),
        n => format!("  +{}", n - 1),
    };
    let mut line = next_line(state, theme, width.saturating_sub(more.width()))?;
    line.push_span(more.fg(theme.text_muted));
    Some(line)
}

/// Volume and repeat changes, typed counts and library updates.
fn message(state: &UiState, theme: &DisplayTheme, width: usize) -> Option<Line<'static>> {
    if let Some(flash) = state.get_flash() {
        return Some(match flash {
            Flash::Volume => volume_slider(state, theme, width),
            Flash::TooSmall => "window too small".fg(theme.text_muted_lit).into(),
            Flash::Repeat => {
                let status = match state.playback.repeat_is_enabled() {
                    true => "on",
                    false => "off",
                };
                let icon = &state.theme.icons().repeat;
                format!("{icon} repeat {status}")
                    .fg(theme.text_muted_lit)
                    .into()
            }
        });
    }

    if let Some(count) = state.key_buffer.pending() {
        return Some(count.to_string().fg(theme.text_primary).into());
    }

    let refresh = state.library_refresh.as_ref()?;
    let percent = format!(" {}%", refresh.percent());
    let label = match refresh.stage() {
        RefreshStage::Parsing => {
            let (c, t) = refresh.counts();
            format!("Processing {c}/{t}")
        }
        stage => stage.label().to_string(),
    };
    let label = match label.width() + percent.width() <= width {
        true => label,
        false => "Updating".to_string(),
    };
    Some(Line::from_iter([
        label.fg(theme.text_muted_lit),
        percent.fg(theme.accent),
    ]))
}

/// How many songs are selected. Drops the word if it doesn't fit.
fn selected(state: &UiState, theme: &DisplayTheme, width: usize) -> Option<Line<'static>> {
    let count = match state.get_multi_select_indices().len() {
        0 => return None,
        n => n,
    };
    let icon = format!("{} ", state.theme.icons().selected).fg(theme.accent);
    let mut line = Line::from_iter([icon, count.to_string().fg(theme.text_muted_lit)]);
    let label = " selected";
    if line.width() + label.len() <= width {
        line.push_span(label.fg(theme.text_muted_lit));
    }
    Some(line)
}

fn volume_slider(state: &UiState, theme: &DisplayTheme, width: usize) -> Line<'static> {
    let volume = state.metrics.volume();
    let track = width.saturating_sub(5).clamp(4, 14);
    let pos = (volume.clamp(0.0, 1.0) * (track - 1) as f32).round() as usize;
    let percent = (volume * 100.0).round() as usize;

    Line::from_iter([
        "─".repeat(pos).fg(theme.text_muted),
        "○".fg(theme.accent),
        "─".repeat(track - 1 - pos).fg(theme.text_muted),
        format!(" {percent:>3}%").fg(theme.text_muted_lit),
    ])
}
