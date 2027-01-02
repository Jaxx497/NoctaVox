use super::{DisplayState, search_state::SearchState};
use crate::{
    Library, PlaybackSession,
    database::DbWorker,
    key_handler::{Incrementor, InputContext, KeyBuffer},
    library::{SimpleSong, SongInfo},
    theme::ThemeConfig,
    ui::{
        Flash, LayoutStyle, Mode, Pane, PlaylistAction, SettingsMode, ThemeManager, UiState,
        popup::{PopupState, PopupType},
        stats::VoxStats,
    },
    visualization::Visualizer,
};
use anyhow::anyhow;
use anyhow::{Error, Result};
use indexmap::IndexMap;
use rand::{SeedableRng, rngs::StdRng, seq::SliceRandom};
use std::{
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};
use voxio::{TapHandle, Vox};

const FLASH_DURATION: Duration = Duration::from_millis(1500);

impl UiState {
    pub fn new(library: Rc<Library>, metrics: Rc<Vox>, tap: TapHandle) -> Self {
        UiState {
            library,
            db_worker: DbWorker::new()
                .expect("Could not establish connection to database for UiState!"),

            nav: DisplayState::new(),
            search: SearchState::new(),
            playback: PlaybackSession::init(),

            stats: VoxStats::default(),
            metrics: Rc::clone(&metrics),
            viz: Visualizer::new(metrics, tap),

            popup: PopupState::new(),
            layout: LayoutStyle::Traditional,
            picked_layout: LayoutStyle::Traditional,
            small_window: false,
            compact: false,
            theme: ThemeManager::new(),

            key_buffer: KeyBuffer::new(),

            albums: Vec::new(),
            playlists: IndexMap::new(),
            legal_songs: Vec::new(),
            legal_songs_dur: Duration::default(),
            shuffle_seed: rand::random::<u64>(),
            shuffle_songs: Vec::new(),

            library_refresh: None,
            flash: None,
        }
    }
}

impl UiState {
    pub fn library(&self) -> &Rc<Library> {
        &self.library
    }

    pub fn sync_library(&mut self, library: Rc<Library>) -> Result<()> {
        self.library = library;

        self.shuffle_songs = {
            let mut songs = self.library.get_all_songs();
            let mut rng = StdRng::seed_from_u64(self.shuffle_seed);
            songs.shuffle(&mut rng);
            songs
        };

        self.get_playlists()?;
        self.sort_albums();
        self.set_legal_songs();

        Ok(())
    }

    pub fn set_error(&mut self, e: Error) {
        self.show_popup(PopupType::Error(e.to_string()));
    }

    pub fn soft_reset(&mut self) {
        if self.popup.is_open() {
            self.close_popup();
        }

        if self.get_mode() == Mode::Search {
            self.set_mode(Mode::Library);
        }

        self.clear_multi_select();
        self.search.input.clear();
        self.set_legal_songs();
    }

    pub fn get_error(&self) -> Option<&str> {
        match &self.popup.current {
            PopupType::Error(e) => Some(e.as_str()),
            _ => None,
        }
    }

    pub fn get_input_context(&self) -> InputContext {
        if self.popup.is_open() {
            return InputContext::Popup(self.popup.current.clone());
        }

        match (self.get_mode(), self.get_pane()) {
            (Mode::Fullscreen, _) => InputContext::Fullscreen,
            (Mode::Library, Pane::SideBar) => InputContext::Sidebar,
            (Mode::Search, Pane::Search) => InputContext::Search,
            (mode, Pane::TrackList) => InputContext::TrackList(mode.clone()),
            (Mode::QUIT, _) => unreachable!(),
            _ => InputContext::TrackList(self.get_mode().clone()),
        }
    }

    pub fn is_text_input_active(&self) -> bool {
        matches!(
            (self.get_pane(), &self.popup.current),
            (Pane::Search, _)
                | (Pane::Popup, PopupType::Settings(SettingsMode::AddRoot))
                | (Pane::Popup, PopupType::Playlist(PlaylistAction::Create))
                | (
                    Pane::Popup,
                    PopupType::Playlist(PlaylistAction::CreateWithSongs)
                )
                | (Pane::Popup, PopupType::Playlist(PlaylistAction::Rename))
        )
    }
}

impl UiState {
    pub fn set_now_playing(&mut self, song: Option<Arc<SimpleSong>>) {
        match &song {
            Some(s) => self.db_worker.set_now_playing_db(s.get_id()),
            None => self.db_worker.clear_now_playing(),
        }
        self.playback.set_now_playing(song);
    }

    pub fn get_now_playing(&self) -> Option<&Arc<SimpleSong>> {
        self.playback.get_now_playing()
    }

    pub fn swap_layout(&mut self) {
        if self.small_window {
            return self.set_flash(Flash::TooSmall);
        }
        self.picked_layout = match self.picked_layout {
            LayoutStyle::Traditional => LayoutStyle::Minimal,
            LayoutStyle::Minimal => LayoutStyle::Traditional,
        };
    }

    pub fn toggle_compact(&mut self) {
        if self.layout == LayoutStyle::Traditional {
            self.compact = !self.compact;
        }
    }

    pub fn single_line_rows(&self) -> bool {
        self.compact || self.layout == LayoutStyle::Minimal
    }

    /// Small windows always show minimal, without changing the layout that was picked.
    pub fn fit_layout(&mut self, small: bool) {
        self.small_window = small;
        self.layout = match small {
            true => LayoutStyle::Minimal,
            false => self.picked_layout,
        };
    }

    /// Shows a short message over the timer or the next song.
    pub fn set_flash(&mut self, flash: Flash) {
        self.flash = Some((flash, Instant::now()));
    }

    pub fn get_flash(&self) -> Option<Flash> {
        self.flash
            .filter(|(_, since)| since.elapsed() < FLASH_DURATION)
            .map(|(flash, _)| flash)
    }

    pub fn insert_history_entry(&mut self, song: &Arc<SimpleSong>) {
        self.db_worker.insert_song_to_history(song.id);
        self.playback.push_history(song);
    }

    pub fn delete_last_history_entry(&self) {
        self.db_worker.delete_history_latest();
    }

    pub fn restore_last_played(&self) -> Result<(u64, f32)> {
        self.db_worker.get_last_played()
    }

    pub fn update_now_playing_elapsed(&self) {
        let elapsed = self.metrics.position().as_secs_f32();
        self.db_worker.update_now_playing(elapsed);
    }

    pub fn borders_enabled(&self) -> bool {
        self.theme.borders
    }

    pub fn is_fullscreen(&self) -> bool {
        matches!(self.get_mode(), Mode::Fullscreen)
    }

    pub fn set_theme(&mut self, theme: ThemeConfig) {
        let borders = self.theme.borders;
        self.theme.cached_focused = ThemeManager::set_display_theme(&theme, true, borders);
        self.theme.cached_unfocused = ThemeManager::set_display_theme(&theme, false, borders);
        self.viz.spectrum_mut().set_decay(theme.spectrum.decay);
        self.theme.active = theme;
    }

    pub fn refresh_current_theme(&mut self) {
        self.theme.update_themes();

        match self.theme.get_current_theme_index() {
            Some(idx) => {
                let theme = self.theme.get_theme_at_index(idx).unwrap_or_default();
                self.set_theme(theme);
            }
            _ => self.set_error(anyhow!(
                "There's a mistake in this theme\nkeeping the last version that worked"
            )),
        }
    }

    pub fn open_theme_manager(&mut self) {
        self.theme.update_themes();

        if let Some(idx) = self.theme.get_current_theme_index() {
            let theme = self.theme.get_theme_at_index(idx).unwrap_or_default();

            self.set_theme(theme);
            self.popup.selection.select(Some(idx));
        }

        self.show_popup(PopupType::ThemeManager);
    }

    pub fn show_keymap_guide(&mut self) {
        self.popup.selection.select(Some(0));
        self.show_popup(PopupType::KeymapGuide);
    }

    pub fn cycle_theme(&mut self, dir: Incrementor) {
        let len = self.theme.theme_lib.len();
        if len < 2 {
            return;
        }

        let idx = self.theme.get_current_theme_index().unwrap_or(0);
        let new_idx = match dir {
            Incrementor::Up => (idx + len - 1) % len,
            Incrementor::Down => (idx + 1) % len,
        };

        self.set_theme(
            self.theme
                .theme_lib
                .get(new_idx)
                .cloned()
                .unwrap_or_default(),
        );
    }

    pub fn toggle_borders(&mut self) {
        self.theme.borders = !self.theme.borders;
        self.set_theme(self.theme.active.clone());
    }
}
