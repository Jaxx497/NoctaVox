use ratatui::{crossterm::event::KeyEvent, widgets::ListState};
use ratatui_textarea::{TextArea, WrapMode};

use crate::{
    get_random_playlist_idea,
    ui_state::{Pane, SettingsMode, UiState, new_textarea, playlist::PlaylistAction},
};

#[derive(PartialEq, Clone)]
pub enum PopupType {
    None,
    Stats,
    Error(String),
    Settings(SettingsMode),
    Playlist(PlaylistAction),
    ThemeManager,
    KeymapGuide,
}

pub struct PopupState {
    pub current: PopupType,
    pub input: TextArea<'static>,
    /// The second field of the import popup
    pub name: TextArea<'static>,
    pub on_name: bool,
    name_typed: bool,
    pub selection: ListState,
    pub cached: Pane,
}

impl PopupState {
    pub(crate) fn new() -> PopupState {
        let mut input = new_textarea("");
        // Popups have one input row, so long text scrolls sideways
        input.set_wrap_mode(WrapMode::None);
        let mut name = new_textarea("");
        name.set_wrap_mode(WrapMode::None);
        name.set_placeholder_text(" taken from the file name ");

        PopupState {
            current: PopupType::None,
            input,
            name,
            on_name: false,
            name_typed: false,
            selection: ListState::default(),
            cached: Pane::Popup,
        }
    }

    fn open(&mut self, popup: PopupType) {
        match &popup {
            PopupType::Playlist(PlaylistAction::Rename)
            | PopupType::Playlist(PlaylistAction::Create)
            | PopupType::Playlist(PlaylistAction::CreateWithSongs) => {
                let placeholder = get_random_playlist_idea();
                self.input.set_placeholder_text(format!(" {placeholder} "));
                self.input.clear();
            }
            PopupType::Playlist(PlaylistAction::Import) => {
                self.input
                    .set_placeholder_text(" ~/Music/playlist.m3u or .csv ");
                self.input.clear();
                self.name.clear();
                self.on_name = false;
                self.name_typed = false;
            }
            PopupType::Playlist(PlaylistAction::Done { .. }) => {
                self.selection.select_first();
            }
            PopupType::Settings(SettingsMode::ViewRoots) => {
                self.input.clear();
            }
            PopupType::Settings(SettingsMode::AddRoot) => {
                self.input
                    .set_placeholder_text(" C:\\Music or ~/music/albums ");
                self.input.clear();
            }

            _ => (),
        }
        self.current = popup
    }

    pub fn is_open(&self) -> bool {
        self.current != PopupType::None
    }

    fn close(&mut self) -> Pane {
        self.current = PopupType::None;
        self.input.clear();
        self.cached.clone()
    }

    fn set_cached_pane(&mut self, pane: Pane) {
        self.cached = pane
    }
}

impl UiState {
    pub fn show_popup(&mut self, popup: PopupType) {
        self.popup.open(popup);
        if self.popup.cached == Pane::Popup {
            let current_pane = self.get_pane().clone();
            self.popup.set_cached_pane(current_pane);
            self.set_pane(Pane::Popup);
        }
    }

    /// Opens an input popup with `text` already typed in.
    pub fn show_prefilled(&mut self, popup: PopupType, text: &str) {
        self.show_popup(popup);
        self.popup.input.clear();
        self.popup.input.insert_str(text);
    }

    pub fn get_popup_string(&self) -> String {
        self.popup.input.lines()[0].trim().to_string()
    }

    pub fn close_popup(&mut self) {
        let pane = self.popup.close();
        self.popup.cached = Pane::Popup;
        self.set_pane(pane);
    }

    pub fn process_popup_input(&mut self, key: &KeyEvent) {
        if self.popup.current != PopupType::Playlist(PlaylistAction::Import) {
            self.popup.input.input(*key);
        } else if self.popup.on_name {
            // Once edited, the name stops following the path
            self.popup.name_typed |= self.popup.name.input(*key);
        } else if self.popup.input.input(*key) && !self.popup.name_typed {
            self.suggest_playlist_name();
        }
    }

    pub fn next_popup_field(&mut self) {
        self.popup.on_name = !self.popup.on_name;
    }
}
