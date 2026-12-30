use super::{LayoutTraditional, SearchBar, SideBar, widgets::SongTable};
use crate::{
    UiState,
    tui::{
        layout_minimal::LayoutMinimal,
        layout_traditional::{TRADITIONAL_MIN_HEIGHT, TRADITIONAL_MIN_WIDTH},
        render_bg,
        widgets::{
            BreadCrumbs, PopupManager, render_fullscreen as player_fullscreen,
            render_minimal as player_minimal, render_status,
            render_traditional as player_traditional,
        },
    },
    ui_state::{LayoutStyle, Pane},
};
use ratatui::{Frame, layout::Rect, widgets::StatefulWidget};

pub fn render(f: &mut Frame, state: &mut UiState) {
    let area = f.area();
    state.fit_layout(
        area.height < TRADITIONAL_MIN_HEIGHT || area.width < TRADITIONAL_MIN_WIDTH,
    );

    if state.is_fullscreen() {
        render_bg(state, f);
        player_fullscreen(area, f.buffer_mut(), state);
    } else {
        match state.layout {
            LayoutStyle::Traditional => render_traditional(area, f, state),
            LayoutStyle::Minimal => render_minimal(area, f, state),
        };
    }

    if state.popup.is_open() {
        PopupManager.render(f.area(), f.buffer_mut(), state);
    }
}

fn render_minimal(area: Rect, f: &mut Frame, state: &mut UiState) {
    let layout = LayoutMinimal::new(area, state);

    render_bg(state, f);

    BreadCrumbs.render(layout.bread_crumbs, f.buffer_mut(), state);
    SearchBar.render(layout.search_bar, f.buffer_mut(), state);

    let pane = match state.get_pane() {
        Pane::Popup => state.popup.cached.clone(),
        p => p.clone(),
    };

    match pane {
        Pane::SideBar => SideBar.render(layout.content, f.buffer_mut(), state),
        _ => SongTable.render(layout.content, f.buffer_mut(), state),
    }

    match state.metrics.is_active() {
        true => player_minimal(layout.wave, layout.song, f.buffer_mut(), state),
        false => render_status(area, f.buffer_mut(), state),
    }
}

fn render_traditional(area: Rect, f: &mut Frame, state: &mut UiState) {
    let layout = LayoutTraditional::new(area, state);

    render_bg(state, f);

    SearchBar.render(layout.search_bar, f.buffer_mut(), state);
    SideBar.render(layout.sidebar, f.buffer_mut(), state);
    SongTable.render(layout.song_window, f.buffer_mut(), state);

    match state.metrics.is_active() {
        true => player_traditional(layout.widget, f.buffer_mut(), state),
        false => render_status(area, f.buffer_mut(), state),
    }
}
