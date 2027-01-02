use crate::{
    config::timing,
    key_handler::*,
    ui::{Mode, Pane, PlaylistAction, PopupType, Root, RowKind, SettingsMode, UiState},
};
use anyhow::Result;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent};

use KeyCode::*;

#[rustfmt::skip]
pub fn handle_key_event(key_event: KeyEvent, state: &mut UiState) -> Option<Action> {

    if !matches!(state.get_input_context(), InputContext::Search | InputContext::Popup(_)) {
        match key_event.code {
            KeyCode::Char(c) if key_event.modifiers == KeyModifiers::NONE => {
                if state.key_buffer.push_digit(c) {
                    return None;
                }
            }
            _ => (),
        }
    }

    let buffer_count = state.key_buffer.take_count();

    if let Some(action) = global_commands(&key_event, state, buffer_count) {
        return Some(action);
    }

    match state.get_input_context() {
        InputContext::Popup(popup)  => handle_popup(&key_event, &popup),
        InputContext::Fullscreen    => handle_fullscreen(&key_event),
        InputContext::TrackList(_)  => handle_tracklist(&key_event, state, buffer_count),
        InputContext::Sidebar       => handle_sidebar(&key_event, state),
        InputContext::Search        => handle_search_pane(&key_event),

        _ => None,
    }
}

fn global_commands(key: &KeyEvent, state: &UiState, mut buf_count: usize) -> Option<Action> {
    let in_search = state.get_pane() == Pane::Search;
    let fullscreen = matches!(state.get_mode(), Mode::Fullscreen);
    let popup_active = state.popup.is_open();

    if buf_count == 0 {
        buf_count = 1
    }

    // Works on every pane, even search
    match (key.modifiers, key.code) {
        (C, Char('c')) => Some(Action::QUIT),

        (C, Char('n')) => Some(Action::PlayNext),
        (C, Char('p')) => Some(Action::PlayPrev),

        // Works on everything except search or popup
        _ if (!in_search && !popup_active && !fullscreen) => match (key.modifiers, key.code) {
            // PLAYBACK COMMANDS
            (X, Esc) => Some(Action::SoftReset),
            (X, Backspace) => Some(Action::ClearKeyBuffer),

            (_, Char('C')) => Some(Action::ThemeManager),
            (X, F(6)) => Some(Action::ThemeRefresh),

            (C, Char('t')) => Some(Action::GoTo(Root::Playlist)),
            (C, Char('q')) => Some(Action::ChangeMode(Mode::Queue)),
            (C, Char('z')) => Some(Action::ChangeMode(Mode::Power)),
            (C, Char('r')) => Some(Action::ToggleRepeat),

            (_, Char('`') | Char('~')) => Some(Action::ViewSettings),
            (X, Char(' ')) => Some(Action::TogglePlayback),
            (C, Char('s')) => Some(Action::Stop),

            (X, Char('n')) => Some(Action::Seek(*SEEK_SMALL)),
            (_, Char('N')) => Some(Action::Seek(*SEEK_LARGE)),

            (X, Char('p')) => Some(Action::Seek(-*SEEK_SMALL)),
            (_, Char('P')) => Some(Action::Seek(-*SEEK_LARGE)),

            // NAVIGATION
            (X, Char('/')) => Some(Action::ChangeMode(Mode::Search)),
            (X, Char('=')) => Some(Action::GoToNowPlaying),
            (_, Char('\\')) => Some(Action::ShowStats),
            (_, Char('?')) => Some(Action::ShowKeymaps),

            (_, Char('+')) => Some(Action::VolumeShift(VOLUME_STEP)),
            (_, Char('-')) => Some(Action::VolumeShift(-VOLUME_STEP)),

            (X, Char('m')) => Some(Action::SwapLayout),
            (_, Char('M')) => Some(Action::ToggleCompact),
            (X, Char('b')) => Some(Action::ToggleBorders),

            // SCROLLING
            (X, Char('j')) | (X, Down) => Some(Action::Scroll(Director::Down(buf_count))),
            (X, Char('k')) | (X, Up) => Some(Action::Scroll(Director::Up(buf_count))),
            (X, Char('d')) => Some(Action::Scroll(Director::Down(SCROLL_MID))),
            (X, Char('u')) => Some(Action::Scroll(Director::Up(SCROLL_MID))),
            (_, Char('D')) => Some(Action::Scroll(Director::Down(SCROLL_XTRA))),
            (_, Char('U')) => Some(Action::Scroll(Director::Up(SCROLL_XTRA))),
            (_, Char('G')) => Some(Action::Scroll(Director::Bottom)),

            (X, Char('[')) => Some(Action::IncrementSidebarSize(-SIDEBAR_INCREMENT)),
            (X, Char(']')) => Some(Action::IncrementSidebarSize(SIDEBAR_INCREMENT)),

            (_, Char('{')) => Some(Action::IncrementWFSmoothness(Incrementor::Down)),
            (_, Char('}')) => Some(Action::IncrementWFSmoothness(Incrementor::Up)),

            (_, Char('<')) | (_, Char(',')) => Some(Action::CycleTheme(Incrementor::Up)),
            (_, Char('>')) | (_, Char('.')) => Some(Action::CycleTheme(Incrementor::Down)),

            (X, Char('f')) | (_, Char('F')) => Some(Action::ChangeMode(Mode::Fullscreen)),

            (X, Char('w')) => Some(Action::NextProgressDisplay),
            (_, Char('W')) => Some(Action::SetProgressDisplay(ProgressDisplay::Waveform)),
            (_, Char('O')) => Some(Action::SetProgressDisplay(ProgressDisplay::Oscilloscope)),
            (_, Char('S')) => Some(Action::SetProgressDisplay(ProgressDisplay::Spectrum)),
            (_, Char('B')) => Some(Action::SetProgressDisplay(ProgressDisplay::ProgressBar)),
            (C, Char('u')) | (X, F(5)) => Some(Action::UpdateLibrary),

            _ => None,
        },
        _ => None,
    }
}

fn handle_tracklist(key: &KeyEvent, state: &UiState, mut buf_count: usize) -> Option<Action> {
    let base_action = match (key.modifiers, key.code) {
        (X, Enter) => Some(Action::Play(buf_count)),

        (X, Char('a')) => Some(Action::AddToPlaylist),
        (C, Char('a')) => Some(Action::GoToAlbum),
        (X, Char('q')) => Some(Action::QueueSong),
        (X, Char('v')) => Some(Action::MultiSelect(buf_count)),
        (C, Char('v')) => Some(Action::ClearMultiSelect),
        (X, Char('g')) => {
            if buf_count == 0 {
                buf_count = 1
            }
            Some(Action::GoToTrack(buf_count))
        }

        (X, Left) | (X, Char('h') | Tab) => Some(Action::ChangeMode(Mode::Library)),
        _ => None,
    };

    if base_action.is_some() {
        return base_action;
    }

    match state.get_mode() {
        Mode::Library => match (key.modifiers, key.code) {
            (_, Char('K')) => Some(Action::ShiftPosition(Incrementor::Up)),
            (_, Char('J')) => Some(Action::ShiftPosition(Incrementor::Down)),
            (_, Char('Q')) => Some(Action::QueueMany {
                sel_type: SelectionType::Legal,
                shuffle: false,
            }),
            (X, Char('s')) => Some(Action::QueueMany {
                sel_type: SelectionType::Multi,
                shuffle: true,
            }),
            (_, Char('V')) => Some(Action::MultiSelectAll),
            (X, Char('x')) => Some(Action::RemoveSong),
            (X, Char('c')) if state.get_legal_songs().is_empty() => Some(Action::CreatePlaylist),
            _ => None,
        },

        Mode::Queue => match (key.modifiers, key.code) {
            (X, Char('x')) => Some(Action::RemoveSong),
            (X, Char('s')) => Some(Action::ShuffleElements),
            (_, Char('V')) => Some(Action::MultiSelectAll),

            (_, Char('K')) => Some(Action::ShiftPosition(Incrementor::Up)),
            (_, Char('J')) => Some(Action::ShiftPosition(Incrementor::Down)),
            _ => None,
        },

        Mode::Power | Mode::Search => match (key.modifiers, key.code) {
            (C, Left) | (C, Char('h')) => Some(Action::SortColumnsPrev),
            (C, Right) | (C, Char('l')) => Some(Action::SortColumnsNext),
            _ => None,
        },
        _ => None,
    }
}

fn handle_sidebar(key: &KeyEvent, state: &UiState) -> Option<Action> {
    let kind = state.selected_row().map(|r| &r.kind);
    let is_header = matches!(kind, Some(RowKind::Category(_) | RowKind::Artist { .. }));
    let is_pl_leaf = matches!(kind, Some(RowKind::Playlist(_)));
    let in_playlists = is_pl_leaf || matches!(kind, Some(RowKind::Category(Root::Playlist)));

    match (key.modifiers, key.code) {
        (X, Enter) => Some(match is_header {
            true => Action::SidebarToggle,
            false => Action::SidebarExpand,
        }),

        (X, Char('l')) | (X, Tab) | (X, Right) => Some(Action::SidebarExpand),

        (X, Char('h')) | (X, Left) => Some(Action::SidebarCollapse),
        (_, Char('L')) => Some(Action::SidebarExpandAll),

        (C, Left) | (C, Char('h')) => Some(Action::ToggleAlbumSort(false)),
        (C, Right) | (C, Char('l')) => Some(Action::ToggleAlbumSort(true)),

        (X, Char('q')) => Some(Action::QueueMany {
            sel_type: SelectionType::Legal,
            shuffle: false,
        }),

        (X, Char('s')) => Some(Action::QueueMany {
            sel_type: SelectionType::Legal,
            shuffle: true,
        }),

        (X, Char('g')) => Some(Action::Scroll(Director::Top)),

        (X, Char('c')) => Some(Action::CreatePlaylist),
        (X, Char('r')) if is_pl_leaf => Some(Action::RenamePlaylist),
        (X, Char('x')) if is_pl_leaf => Some(Action::DeletePlaylist),
        (X, Char('i')) if in_playlists => Some(Action::ImportPlaylist),
        (X, Char('e')) if is_pl_leaf => Some(Action::ExportPlaylist),

        _ => None,
    }
}

fn handle_search_pane(key: &KeyEvent) -> Option<Action> {
    match (key.modifiers, key.code) {
        (X, Esc) => Some(Action::ChangeMode(Mode::Library)),
        (X, Tab) | (X, Enter) => Some(Action::SendSearch),
        (C, Char('a')) => Some(Action::GoToAlbum),

        (_, Left) | (C, Char('h')) => Some(Action::SortColumnsPrev),
        (_, Right) | (C, Char('l')) => Some(Action::SortColumnsNext),
        (C, Enter) | (S, Enter) => None,
        (_, Char(x)) if ILLEGAL_CHARS.contains(&x) => None,

        _ => Some(Action::UpdateSearch(*key)),
    }
}

fn handle_fullscreen(key: &KeyEvent) -> Option<Action> {
    let action = match (key.modifiers, key.code) {
        (X, Char(' ')) => Action::TogglePlayback,
        (X, F(6)) => Action::ThemeRefresh,

        (X, Char('n')) => Action::Seek(*SEEK_SMALL),
        (_, Char('N')) => Action::Seek(*SEEK_LARGE),

        (X, Char('p')) => Action::Seek(-*SEEK_SMALL),
        (_, Char('P')) => Action::Seek(-*SEEK_LARGE),

        (_, Char('+')) => Action::VolumeShift(VOLUME_STEP),
        (_, Char('-')) => Action::VolumeShift(-VOLUME_STEP),
        (C, Char('r')) => Action::ToggleRepeat,

        (X, Char('w')) => Action::NextProgressDisplay,

        (_, Char('W')) => Action::SetProgressDisplay(ProgressDisplay::Waveform),
        (_, Char('O')) => Action::SetProgressDisplay(ProgressDisplay::Oscilloscope),
        (_, Char('S')) => Action::SetProgressDisplay(ProgressDisplay::Spectrum),
        (_, Char('B')) => Action::SetProgressDisplay(ProgressDisplay::ProgressBar),

        (_, Char('<')) => Action::CycleTheme(Incrementor::Up),
        (_, Char('>')) => Action::CycleTheme(Incrementor::Down),

        (_, Char('{')) => Action::IncrementWFSmoothness(Incrementor::Down),
        (_, Char('}')) => Action::IncrementWFSmoothness(Incrementor::Up),

        _ => Action::RevertFullscreen,
    };

    Some(action)
}

fn handle_popup(key: &KeyEvent, popup: &PopupType) -> Option<Action> {
    match popup {
        PopupType::Settings(s) => root_manager(key, s),
        PopupType::Playlist(p) => handle_playlist(key, p),
        PopupType::ThemeManager => handle_themeing(key),
        PopupType::KeymapGuide => handle_keymap_guide(key),
        _ => Some(Action::ClosePopup),
    }
}

fn root_manager(key: &KeyEvent, variant: &SettingsMode) -> Option<Action> {
    use SettingsMode::*;
    match variant {
        ViewRoots => match key.code {
            Char('a') => Some(Action::RootAdd),
            Char('d') => Some(Action::RootRemove),
            Up | Char('k') => Some(Action::PopupScroll(Incrementor::Up)),
            Down | Char('j') => Some(Action::PopupScroll(Incrementor::Down)),
            Char('~') | Char('`') => Some(Action::ClosePopup),
            Esc => Some(Action::ClosePopup),
            _ => None,
        },
        AddRoot => match key.code {
            Esc => Some(Action::ViewSettings),
            Enter => Some(Action::RootConfirm),
            _ => Some(Action::PopupInput(*key)),
        },
        RemoveRoot => match key.code {
            Esc => Some(Action::ViewSettings),
            Enter => Some(Action::RootConfirm),
            _ => None,
        },
    }
}

fn handle_playlist(key: &KeyEvent, variant: &PlaylistAction) -> Option<Action> {
    use PlaylistAction::*;

    if key.code == Esc {
        return Some(Action::ClosePopup);
    }

    match variant {
        Create => match key.code {
            Enter => Some(Action::CreatePlaylistConfirm),
            _ => Some(Action::PopupInput(*key)),
        },
        Delete => match key.code {
            Enter => Some(Action::DeletePlaylistConfirm),
            _ => Some(Action::PopupInput(*key)),
        },
        AddSong => match key.code {
            Up | Char('k') => Some(Action::PopupScroll(Incrementor::Up)),
            Down | Char('j') => Some(Action::PopupScroll(Incrementor::Down)),
            Enter | Char('a') => Some(Action::AddToPlaylistConfirm),
            Char('c') => Some(Action::CreatePlaylistWithSongs),
            _ => None,
        },
        CreateWithSongs => match key.code {
            Enter => Some(Action::CreatePlaylistWithSongsConfirm),
            _ => Some(Action::PopupInput(*key)),
        },
        Rename => match key.code {
            Enter => Some(Action::RenamePlaylistConfirm),
            _ => Some(Action::PopupInput(*key)),
        },
        Import => match key.code {
            Enter => Some(Action::ImportPlaylistConfirm),
            Tab | BackTab | Up | Down => Some(Action::PopupNextField),
            _ => Some(Action::PopupInput(*key)),
        },
        Done { .. } => match key.code {
            Up | Char('k') => Some(Action::PopupScroll(Incrementor::Up)),
            Down | Char('j') => Some(Action::PopupScroll(Incrementor::Down)),
            Enter => Some(Action::ClosePopup),
            _ => None,
        },
        Export => match key.code {
            Enter => Some(Action::ExportPlaylistConfirm),
            _ => Some(Action::PopupInput(*key)),
        },
        Overwrite(_) => match key.code {
            Enter => Some(Action::ExportPlaylistConfirm),
            _ => None,
        },
    }
}

fn handle_keymap_guide(key: &KeyEvent) -> Option<Action> {
    let director = match key.code {
        Up | Char('k') => Director::Up(1),
        Down | Char('j') => Director::Down(1),
        Char('u') => Director::Up(SCROLL_MID),
        Char('d') => Director::Down(SCROLL_MID),
        Char('U') => Director::Up(SCROLL_XTRA),
        Char('D') => Director::Down(SCROLL_XTRA),
        Char('g') => Director::Top,
        Char('G') => Director::Bottom,
        _ => return Some(Action::ClosePopup),
    };
    Some(Action::Scroll(director))
}

fn handle_themeing(key: &KeyEvent) -> Option<Action> {
    match key.code {
        Up | Char('k') => Some(Action::PopupScroll(Incrementor::Up)),
        Down | Char('j') => Some(Action::PopupScroll(Incrementor::Down)),
        _ => Some(Action::ClosePopup),
    }
}

pub fn next_event() -> Result<Option<Event>> {
    match event::poll(timing().refresh_rate)? {
        true => Ok(Some(event::read()?)),
        false => Ok(None),
    }
}
