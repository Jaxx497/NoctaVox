mod action;
mod key_buffer;
mod keymap_help;

use std::collections::HashSet;
use std::sync::LazyLock;

pub use action::handle_key_event;
pub use action::next_event;
pub use key_buffer::KeyBuffer;
pub use keymap_help::{HelpSection, help_sections};
use ratatui::crossterm::event::KeyEvent;
use ratatui::crossterm::event::KeyModifiers;

use crate::ui_state::Mode;
use crate::ui_state::Pane;
use crate::ui_state::PopupType;
use crate::ui_state::Root;
use crate::user_config;
use crate::visualization::ProgressDisplay;

static ILLEGAL_CHARS: LazyLock<HashSet<char>> = LazyLock::new(|| HashSet::from([';']));

const X: KeyModifiers = KeyModifiers::NONE;
const S: KeyModifiers = KeyModifiers::SHIFT;
const C: KeyModifiers = KeyModifiers::CONTROL;

pub static SEEK_SMALL: LazyLock<f64> = LazyLock::new(|| user_config().general.seek_small);
pub static SEEK_LARGE: LazyLock<f64> = LazyLock::new(|| user_config().general.seek_large);

const VOLUME_STEP: f32 = 0.1;

const SCROLL_MID: usize = 5;
const SCROLL_XTRA: usize = 50;
const SIDEBAR_INCREMENT: isize = 1;

pub enum Action {
    // Player Controls
    Play(usize),
    Stop,
    TogglePlayback,
    PlayNext,
    PlayPrev,
    Seek(f64),
    VolumeShift(f32),

    // Queue & Playlist Actions
    QueueSong,
    QueueMany {
        sel_type: SelectionType,
        shuffle: bool,
    },
    RemoveSong,

    ToggleRepeat,

    AddToPlaylist,
    AddToPlaylistConfirm,

    CreatePlaylistWithSongs,
    CreatePlaylistWithSongsConfirm,

    // Updating App State
    UpdateLibrary,
    SendSearch,
    UpdateSearch(KeyEvent),
    SortColumnsNext,
    SortColumnsPrev,
    ToggleAlbumSort(bool),
    ChangeMode(Mode),
    ChangePane(Pane),
    GoToTrack(usize),
    GoToAlbum,
    GoTo(Root),
    GoToNowPlaying,
    Scroll(Director),

    MultiSelect(usize),
    MultiSelectAll,
    ClearMultiSelect,
    ClearKeyBuffer,

    // Playlists
    CreatePlaylist,
    CreatePlaylistConfirm,

    DeletePlaylist,
    DeletePlaylistConfirm,

    RenamePlaylist,
    RenamePlaylistConfirm,

    ImportPlaylist,
    ImportPlaylistConfirm,
    PopupNextField,

    ExportPlaylist,
    ExportPlaylistConfirm,

    ShiftPosition(Incrementor),
    ShuffleElements,

    SwapLayout,

    // Display
    CycleTheme(Incrementor),
    ThemeManager,
    ThemeRefresh,
    ToggleBorders,

    SidebarToggle,
    SidebarExpand,
    SidebarCollapse,
    SidebarExpandAll,

    IncrementWFSmoothness(Incrementor),
    IncrementSidebarSize(isize),

    SetProgressDisplay(ProgressDisplay),
    NextProgressDisplay,
    ToggleProgressDisplay,
    RevertFullscreen,

    PopupScroll(Incrementor),
    PopupInput(KeyEvent),
    ShowStats,
    ShowKeymaps,

    ClosePopup,

    // Errors, Convenience & Other
    ViewSettings,
    RootAdd,
    RootRemove,
    RootConfirm,

    HandleErrors,
    SoftReset,
    QUIT,
}

pub enum InputContext {
    Sidebar,
    TrackList(Mode),
    Fullscreen,
    Search,
    Queue,
    Popup(PopupType),
}

pub enum SelectionType {
    Multi,
    Legal,
}

pub enum Director {
    Up(usize),
    Down(usize),
    Top,
    Bottom,
}

pub enum Incrementor {
    Up,
    Down,
}
