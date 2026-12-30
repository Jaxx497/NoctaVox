use super::{AlbumSort, Mode, Pane, TableSort, UiState};
use crate::{
    key_handler::{Director, Incrementor},
    library::{Album, Playlist, SimpleSong, SongInfo},
    ui_state::{NodeKey, PlaylistAction, PopupType, Root, Sidebar, domain::RowKind},
};
use anyhow::{Context, Result, anyhow, bail};
use indexmap::IndexSet;
use ratatui::widgets::TableState;
use std::{sync::Arc, time::Duration};

pub struct DisplayState {
    mode: Mode,
    mode_cached: Option<Mode>,
    pane: Pane,

    table_sort: TableSort,
    pub table_pos: TableState,
    table_pos_cached: usize,

    pub sidebar: Sidebar,

    pub multi_select: IndexSet<usize>,
}

impl DisplayState {
    pub fn new() -> Self {
        DisplayState {
            mode: Mode::Library,
            mode_cached: None,
            pane: Pane::TrackList,

            table_sort: TableSort::Title,

            sidebar: Sidebar::new(),

            table_pos: TableState::default().with_selected(0),
            table_pos_cached: 0,

            multi_select: IndexSet::default(),
        }
    }

    pub fn get_table_idx(&self) -> Result<usize> {
        self.table_pos
            .selected()
            .ok_or_else(|| anyhow!("No song selected"))
    }

    pub fn get_album_sort(&self) -> &AlbumSort {
        &self.sidebar.album_sort
    }

    pub fn get_table_sort(&self) -> &TableSort {
        &self.table_sort
    }
}

impl Default for DisplayState {
    fn default() -> Self {
        Self::new()
    }
}

impl UiState {
    pub fn get_pane(&self) -> &Pane {
        &self.nav.pane
    }

    pub fn set_pane(&mut self, pane: Pane) {
        self.nav.pane = pane;
    }

    pub fn get_mode(&self) -> &Mode {
        &self.nav.mode
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.clear_multi_select();
        if let Mode::Power = self.nav.mode {
            self.nav.table_pos_cached = self
                .nav
                .table_pos
                .selected()
                .unwrap_or(self.nav.table_pos_cached)
        }

        match mode {
            Mode::Power => {
                self.nav.pane = Pane::TrackList;
                self.nav.mode = Mode::Power;
                self.nav.table_sort = TableSort::Title;
                self.set_legal_songs();
                self.nav.table_pos.select(Some(self.nav.table_pos_cached));
            }
            Mode::Library => {
                self.nav.mode = Mode::Library;
                self.nav.pane = Pane::SideBar;

                self.rebuild_rows();
                self.set_legal_songs();
            }
            Mode::Fullscreen => {
                if self.metrics.is_active() {
                    self.nav.mode_cached = Some(self.nav.mode.to_owned());
                    self.nav.mode = Mode::Fullscreen
                }
            }
            Mode::Queue => {
                if !self.playback.queue_is_empty() {
                    *self.nav.table_pos.offset_mut() = 0;
                    self.nav.mode = Mode::Queue;
                    self.nav.pane = Pane::TrackList;
                    self.set_legal_songs()
                } else {
                    self.set_error(anyhow!("Your queue is empty\npress q on a song to add it"));
                }
            }
            Mode::Search => {
                self.nav.table_sort = TableSort::Title;
                if self.nav.mode != Mode::Search {
                    self.search.input.clear();
                }
                self.nav.mode = Mode::Search;
                self.nav.pane = Pane::Search;
                self.set_legal_songs();
            }
            Mode::QUIT => {
                let _ = self.save_state();
                self.nav.mode = Mode::QUIT;
            }
        }
    }

    pub fn get_selected_song(&mut self) -> Result<Arc<SimpleSong>> {
        if self.legal_songs.is_empty() {
            self.nav.table_pos.select(None);
            bail!("There are no songs here");
        }

        match self.nav.mode {
            Mode::Power | Mode::Library | Mode::Search | Mode::Queue => {
                let idx = self.nav.get_table_idx()?;

                self.legal_songs
                    .get(idx)
                    .cloned()
                    .context("No song selected")
            }
            _ => Err(anyhow!("Should not be reachable")),
        }
    }

    pub fn get_selected_album(&self) -> Option<&Album> {
        if self.get_mode() != Mode::Library {
            return None;
        }
        match &self.selected_row()?.kind {
            RowKind::LoneAlbum { id, .. } | RowKind::Album(id) => self.library.albums.get(id),
            _ => None,
        }
    }

    pub fn get_selected_playlist(&self) -> Option<&Playlist> {
        match &self.selected_row()?.kind {
            RowKind::Playlist(id) => self.playlists.get(id),
            _ => None,
        }
    }

    pub fn toggle_album_sort(&mut self, next: bool) {
        if self.get_selected_root() == Root::Library
            && !self.is_collapsed(&NodeKey::Root(Root::Library))
        {
            self.nav.sidebar.album_sort = match next {
                true => self.nav.sidebar.album_sort.next(),
                false => self.nav.sidebar.album_sort.prev(),
            };

            let fallback = match &self.selected_row().map(|r| &r.kind) {
                Some(RowKind::Artist { children, .. }) => children.first().copied(),
                _ => None,
            };
            self.sort_albums();
            if let Some(id) = fallback {
                self.select_by_key(&NodeKey::Album(id));
            }

            self.set_legal_songs();
        }
    }

    pub(super) fn sort_albums(&mut self) {
        self.albums = self
            .library
            .albums
            .values()
            .cloned()
            .collect::<Vec<Album>>();

        match self.nav.sidebar.album_sort {
            AlbumSort::Artist => self
                .albums
                .sort_by_cached_key(|a| (a.artist.to_lowercase(), a.year)),
            AlbumSort::Title => self.albums.sort_by_cached_key(|s| s.title.to_lowercase()),
            AlbumSort::Year => self.albums.sort_by_key(|s| s.year),
        }

        self.rebuild_rows();
    }

    pub(crate) fn next_song_column(&mut self) {
        if self.search.len() < 1 {
            self.nav.table_sort = self.nav.table_sort.next();
            self.set_legal_songs();
        }
    }

    pub(crate) fn prev_song_column(&mut self) {
        if self.search.len() < 1 {
            self.nav.table_sort = self.nav.table_sort.prev();
            self.set_legal_songs();
        }
    }

    fn sort_by_table_column(&mut self) {
        match self.nav.table_sort {
            TableSort::Title => {
                self.legal_songs.sort_by(|a, b| a.title.cmp(&b.title));
            }
            TableSort::Artist => self
                .legal_songs
                .sort_by_cached_key(|s| s.get_artist().to_lowercase()),
            TableSort::Album => self
                .legal_songs
                .sort_by_cached_key(|s| s.get_album().to_lowercase()),
            TableSort::Duration => self.legal_songs.sort_by_key(|s| s.get_duration()),
        };
    }

    pub(crate) fn go_to_now_playing(&mut self) -> Result<()> {
        if let Some(np) = &self.get_now_playing() {
            let np = Arc::clone(np);
            let album_id = np.album_id;

            self.set_mode(Mode::Library);
            self.focus_album(album_id);
            self.set_pane(Pane::TrackList);
            self.set_legal_songs();

            let idx = self.legal_songs.iter().position(|s| s.id == np.id);

            self.nav.table_pos.select(idx);
        }

        Ok(())
    }

    /// Numbers past the end go to the last song.
    pub(crate) fn jump_to_track(&mut self, count: usize) {
        if let Some(last) = self.legal_songs.len().checked_sub(1) {
            let idx = count.saturating_sub(1).min(last);
            self.nav.table_pos.select(Some(idx));
        }
    }

    pub(crate) fn go_to_track(&mut self, count: usize) -> Result<()> {
        let range = self.legal_songs.len();
        if (count > range) || (count < 1) {
            match range {
                0 => bail!("There are no songs here"),
                1 => bail!("There's only 1 song here"),
                n => bail!("There are only {n} songs here"),
            }
        }

        self.nav.table_pos.select(Some(count - 1));

        Ok(())
    }

    pub(crate) fn go_to_album(&mut self) -> Result<()> {
        if let Ok(this_song) = self.get_selected_song() {
            let album_id = this_song.album_id;

            self.set_mode(Mode::Library);
            self.set_pane(Pane::TrackList);

            let track_pos = self
                .library
                .albums
                .get(&album_id)
                .context("Invalid album index")?
                .tracklist
                .iter()
                .position(|s| s.id == this_song.id)
                .unwrap_or(0);

            self.focus_album(album_id);
            self.set_legal_songs();

            self.nav.table_pos.select(Some(track_pos));
            *self.nav.table_pos.offset_mut() = 0;
        } else {
            self.set_mode(Mode::Library);
            self.set_pane(Pane::SideBar);
        }

        Ok(())
    }

    pub(crate) fn go_to(&mut self, root: Root) {
        let not = match root {
            Root::Library => Root::Playlist,
            Root::Playlist => Root::Library,
        };

        self.nav.sidebar.collapsed.insert(NodeKey::Root(not));
        self.nav.sidebar.collapsed.remove(&NodeKey::Root(root));
        self.nav.sidebar.prev_folds.clear();
        self.rebuild_rows();
        if let Some(row) = self.selected_row()
            && row.root() != root
        {
            self.select_by_key(&NodeKey::Root(root));
        }
        self.set_legal_songs();
    }

    pub fn get_legal_songs(&self) -> &[Arc<SimpleSong>] {
        self.legal_songs.as_slice()
    }

    pub fn get_legal_songs_dur(&self) -> Duration {
        self.legal_songs_dur
    }

    pub(crate) fn set_legal_songs(&mut self) {
        match &self.nav.mode {
            Mode::Power => {
                self.legal_songs = self.library.get_all_songs().to_vec();
                self.sort_by_table_column();
            }
            Mode::Library => {
                self.legal_songs = match self.selected_row().cloned() {
                    Some(row) => self.songs_for_row(&row),
                    None => Vec::new(),
                }
            }
            Mode::Queue => {
                if self.playback.peek_queue().is_none() {
                    self.set_mode(Mode::Library);
                    self.legal_songs = match self.selected_row().cloned() {
                        Some(row) => self.songs_for_row(&row),
                        None => Vec::new(),
                    }
                } else {
                    self.legal_songs = self.playback.get_queue();
                }
            }

            Mode::Search => match self.search.is_ready() {
                true => self.filter_songs_by_search(),
                false => self.legal_songs.clear(),
            },
            _ => (),
        }

        self.legal_songs_dur = self
            .get_legal_songs()
            .iter()
            .map(|s| s.get_duration())
            .sum();

        match self.legal_songs.len() {
            0 => self.nav.table_pos.select(None),
            x => {
                let idx = self.nav.table_pos.selected().unwrap_or(0).min(x - 1);
                self.nav.table_pos.select(Some(idx));
            }
        }
    }

    pub fn revert_fullscreen(&mut self) {
        if self.is_fullscreen() {
            self.nav.mode = self.nav.mode_cached.take().unwrap_or_default();
            // Falls back to the library if the queue ran out in the meantime.
            self.set_legal_songs();
        }
    }
}

impl UiState {
    pub fn scroll(&mut self, director: Director) {
        match self.nav.pane {
            Pane::SideBar => self.scroll_sidebar(&director),
            Pane::TrackList => match director {
                Director::Top => self.scroll_to_top(),
                Director::Bottom => self.scroll_to_bottom(),
                _ => self.scroll_tracklist(&director),
            },
            Pane::Popup => self.scroll_keymap_guide(&director),
            _ => (),
        }
    }

    /// Scrolls by line, with no cursor. The widget stops it at the last line.
    fn scroll_keymap_guide(&mut self, director: &Director) {
        let line = self.popup.selection.selected().unwrap_or(0);
        self.popup.selection.select(Some(match director {
            Director::Up(x) => line.saturating_sub(*x),
            Director::Down(x) => line.saturating_add(*x),
            Director::Top => 0,
            Director::Bottom => usize::MAX,
        }));
    }

    fn scroll_tracklist(&mut self, director: &Director) {
        if !self.legal_songs.is_empty() {
            let len = self.legal_songs.len();
            let selected_idx = self.nav.table_pos.selected();

            let new_pos = match director {
                Director::Up(x) => selected_idx
                    .map(|idx| (idx + len - (x % len)) % len)
                    .unwrap_or(0),
                Director::Down(x) => selected_idx.map(|idx| (idx + x) % len).unwrap_or(0),
                _ => unreachable!(),
            };
            self.nav.table_pos.select(Some(new_pos));
        }
    }

    fn scroll_sidebar(&mut self, director: &Director) {
        let len = self.nav.sidebar.rows.len();
        if len != 0 {
            let idx = self.nav.sidebar.pos.selected().unwrap_or(0);
            let new_pos = match director {
                Director::Up(x) => (idx + len - (x % len)) % len,
                Director::Down(x) => (idx + x) % len,
                Director::Top => 0,
                Director::Bottom => len - 1,
            };

            self.nav.sidebar.pos.select(Some(new_pos));
            *self.nav.table_pos.offset_mut() = 0;
            self.set_legal_songs();
        }
    }

    fn scroll_to_top(&mut self) {
        if let Pane::TrackList = &self.nav.pane {
            self.nav.table_pos.select_first()
        }
    }

    fn scroll_to_bottom(&mut self) {
        if let Pane::TrackList = self.nav.pane {
            let last = self.legal_songs.len().saturating_sub(1);
            self.nav.table_pos.select(Some(last))
        }
    }

    pub(crate) fn popup_scroll(&mut self, i: Incrementor) {
        match i {
            Incrementor::Up => self.popup_scroll_up(),
            Incrementor::Down => self.popup_scroll_down(),
        }
    }

    fn popup_scroll_up(&mut self) {
        let popup_type = &self.popup.current;

        let list_len = match popup_type {
            PopupType::Settings(_) => self.get_roots().len(),
            PopupType::Playlist(PlaylistAction::Done { missed, .. }) => missed.len(),
            PopupType::Playlist(_) => self.playlists.len(),
            PopupType::ThemeManager => self.theme.theme_lib.len(),
            _ => return,
        };

        if list_len > 0 {
            let current = self.popup.selection.selected().unwrap_or(0);
            let new_selection = match current > 0 {
                true => current - 1,
                false => list_len - 1, // Wrap to bottom
            };
            self.popup.selection.select(Some(new_selection));

            if matches!(popup_type, PopupType::ThemeManager) {
                self.switch_theme();
            }
        }
    }

    fn popup_scroll_down(&mut self) {
        let popup_type = &self.popup.current;

        let list_len = match popup_type {
            PopupType::Settings(_) => self.get_roots().len(),
            PopupType::Playlist(PlaylistAction::Done { missed, .. }) => missed.len(),
            PopupType::Playlist(_) => self.playlists.len(),
            PopupType::ThemeManager => self.theme.theme_lib.len(),
            _ => return,
        };

        if list_len > 0 {
            let current = self.popup.selection.selected().unwrap_or(0);
            let new_selection = (current + 1) % list_len; // Wrap to top
            self.popup.selection.select(Some(new_selection));
        }

        if matches!(popup_type, PopupType::ThemeManager) {
            self.switch_theme();
        }
    }

    fn switch_theme(&mut self) {
        if let Some(idx) = self.popup.selection.selected()
            && let Some(theme) = self.theme.theme_lib.get(idx)
        {
            self.set_theme(theme.clone());
        }
    }
}
