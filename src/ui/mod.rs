mod display_state;
mod domain;
mod multi_select;
mod player_snapshot;
mod playlist;
mod popup;
mod search_state;
mod settings;
mod sidebar;
mod stats;
mod ui_snapshot;
mod ui_state;

use std::{
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

pub use display_state::DisplayState;
pub use domain::{AlbumSort, Flash, Mode, NodeKey, Pane, Root, RowKind, SidebarRow, TableSort};
use indexmap::IndexMap;
pub use player_snapshot::PlayerSnapshot;
pub use playlist::PlaylistAction;
pub use popup::PopupType;
use ratatui_textarea::WrapMode;
pub use search_state::MatchSpans;
pub use settings::SettingsMode;
pub use sidebar::Sidebar;
pub use stats::LibraryStats;
pub use ui_snapshot::UiSnapshot;
use voxio::Vox;

use crate::{
    Library, PlaybackSession,
    database::DbWorker,
    key_handler::KeyBuffer,
    library::{Album, Playlist, RefreshProgress, SimpleSong},
    theme::ThemeManager,
    ui::{popup::PopupState, search_state::SearchState, stats::VoxStats},
    visualization::Visualizer,
};

#[derive(Clone, Copy, PartialEq)]
pub enum LayoutStyle {
    Traditional,
    Minimal,
}

impl std::fmt::Display for LayoutStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LayoutStyle::Minimal => write!(f, "mini"),
            _ => write!(f, "trad"),
        }
    }
}

impl LayoutStyle {
    pub fn from_snapshot(s: &str) -> Self {
        match s {
            "mini" => LayoutStyle::Minimal,
            _ => LayoutStyle::Traditional,
        }
    }
}

pub struct UiState {
    library: Rc<Library>,
    db_worker: DbWorker,

    pub(crate) metrics: Rc<Vox>,
    pub(crate) playback: PlaybackSession,
    pub(crate) nav: DisplayState,

    pub(crate) search: SearchState,
    pub(crate) popup: PopupState,
    pub(crate) theme: ThemeManager,

    pub(crate) layout: LayoutStyle,
    picked_layout: LayoutStyle,
    small_window: bool,
    compact: bool,
    pub(crate) stats: VoxStats,
    pub(crate) viz: Visualizer,

    pub(crate) albums: Vec<Album>,
    pub(crate) playlists: IndexMap<i64, Playlist>,
    legal_songs: Vec<Arc<SimpleSong>>,
    shuffle_songs: Vec<Arc<SimpleSong>>,
    legal_songs_dur: Duration,
    shuffle_seed: u64,

    pub library_refresh: Option<Arc<RefreshProgress>>,
    flash: Option<(Flash, Instant)>,
    pub key_buffer: KeyBuffer,
}

fn new_textarea(placeholder: &str) -> ratatui_textarea::TextArea<'static> {
    let mut search = ratatui_textarea::TextArea::default();
    search.set_wrap_mode(WrapMode::WordOrGlyph);
    search.set_cursor_line_style(ratatui::style::Style::default());
    search.set_placeholder_text(format!(" {placeholder}: "));

    search
}
