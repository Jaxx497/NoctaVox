use crate::{
    library::{Playlist, PlaylistSong},
    strip_win_prefix, transfer,
    ui_state::{NodeKey, PopupType, Root, UiState},
};
use anyhow::{Context, Result, anyhow, bail};
use std::path::{Path, PathBuf};

#[derive(PartialEq, Clone)]
pub enum PlaylistAction {
    Create,
    AddSong,
    Delete,
    Rename,
    CreateWithSongs,
    Import,
    /// How an import or export went
    Done {
        title: &'static str,
        summary: String,
        path: String,
        /// What follows the path: ("to ", playlist) after an import
        to: Option<(&'static str, String)>,
        missed: Vec<String>,
    },
    Export,
    Overwrite(PathBuf),
}

impl UiState {
    pub fn get_playlists(&mut self) -> Result<()> {
        let playlist_db = self.db_worker.build_playlists()?;
        let songs_map = self.library.get_songs_map();

        self.playlists = playlist_db
            .iter()
            .map(|((id, name), track_ids)| {
                let tracklist = track_ids
                    .iter()
                    .filter_map(|&s_id| {
                        let ps_id = s_id.0;
                        let simple_song = songs_map.get(&s_id.1)?.clone();

                        Some(PlaylistSong {
                            id: ps_id,
                            song: simple_song,
                        })
                    })
                    .collect::<Vec<PlaylistSong>>();

                (*id, Playlist::new(*id, name.to_string(), tracklist))
            })
            .collect();

        Ok(())
    }

    pub(crate) fn name_taken(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        self.playlists
            .values()
            .any(|p| p.name.to_lowercase() == name)
    }

    /// The typed name, if a new playlist can have it.
    fn new_playlist_name(&self) -> Result<String> {
        let name = self.get_popup_string();

        if name.is_empty() {
            bail!("Give the playlist a name first");
        }
        if self.name_taken(&name) {
            bail!("You already have a playlist with that name");
        }
        Ok(name)
    }

    pub fn create_playlist_popup(&mut self) {
        self.show_popup(PopupType::Playlist(PlaylistAction::Create));
    }

    pub fn create_playlist(&mut self) -> Result<()> {
        let name = self.new_playlist_name()?;

        self.db_worker.create_playlist(name)?;

        self.get_playlists()?;

        self.rebuild_rows();
        let playlist = self
            .playlists
            .first()
            .map(|(_, p)| p)
            .ok_or(anyhow!("Could not open the new playlist"))?;
        self.select_by_key(&NodeKey::Playlist(playlist.id));
        self.set_legal_songs();
        self.close_popup();
        Ok(())
    }

    pub fn rename_playlist_popup(&mut self) {
        if self.get_selected_playlist().is_some() {
            self.show_popup(PopupType::Playlist(PlaylistAction::Rename));
        }
    }

    pub fn rename_playlist(&mut self) -> Result<()> {
        let playlist = self
            .get_selected_playlist()
            .ok_or_else(|| anyhow!("No playlist selected"))?;

        let new_name = self.get_popup_string();

        if new_name.is_empty() {
            bail!("Give the playlist a name first");
        }

        if self
            .playlists
            .values()
            .filter(|p| p.id != playlist.id)
            .any(|p| p.name.to_lowercase() == new_name.to_lowercase())
        {
            bail!("You already have a playlist with that name");
        }

        self.db_worker.rename_playlist(playlist.id, new_name)?;

        self.get_playlists()?;
        self.rebuild_rows();
        self.set_legal_songs();

        self.close_popup();
        Ok(())
    }

    pub fn delete_playlist_popup(&mut self) {
        if self.get_selected_playlist().is_some() {
            self.show_popup(PopupType::Playlist(PlaylistAction::Delete))
        }
    }

    pub fn delete_playlist(&mut self) -> Result<()> {
        if let Some(playlist) = self.get_selected_playlist() {
            let playlist_id = playlist.id;
            self.db_worker.delete_playlist(playlist_id)?;

            self.get_playlists()?;
            self.rebuild_rows();
            self.select_by_key(&NodeKey::Root(Root::Playlist));
            self.set_legal_songs();
        }

        self.close_popup();

        Ok(())
    }

    pub fn add_to_playlist_popup(&mut self) {
        if self.legal_songs.is_empty() {
            return;
        }
        self.popup.selection.select_first();
        self.show_popup(PopupType::Playlist(PlaylistAction::AddSong));
    }

    pub fn add_to_playlist(&mut self) -> Result<()> {
        match self.popup.selection.selected() {
            Some(playlist_idx) => {
                let Some((&playlist_id, _)) = self.playlists.get_index(playlist_idx) else {
                    return Ok(());
                };
                match self.multi_select_empty() {
                    true => {
                        let song_id = self.get_selected_song()?.id;

                        self.db_worker.add_to_playlist(song_id, playlist_id)?;
                    }
                    false => {
                        let song_ids = self
                            .get_multi_select_songs()
                            .iter()
                            .map(|s| s.id)
                            .collect::<Vec<_>>();

                        self.db_worker
                            .add_to_playlist_multi(song_ids, playlist_id)?;
                        self.clear_multi_select();
                    }
                }
                self.close_popup()
            }
            None => bail!("Could not add to playlist"),
        };

        self.get_playlists()?;
        self.set_legal_songs();

        Ok(())
    }

    pub fn create_playlist_with_songs_popup(&mut self) {
        self.show_popup(PopupType::Playlist(PlaylistAction::CreateWithSongs));
    }

    pub fn create_playlist_with_songs(&mut self) -> Result<()> {
        let name = self.new_playlist_name()?;

        self.db_worker.create_playlist(name)?;
        self.get_playlists()?;

        if let Some(new_playlist) = self.playlists.first().map(|(_, p)| p) {
            let playlist_id = new_playlist.id;

            if !self.multi_select_empty() {
                let song_ids = self
                    .get_multi_select_songs()
                    .iter()
                    .map(|s| s.id)
                    .collect::<Vec<_>>();
                self.db_worker
                    .add_to_playlist_multi(song_ids, playlist_id)?;
                self.clear_multi_select();
            } else if let Ok(song) = self.get_selected_song() {
                self.db_worker.add_to_playlist(song.id, playlist_id)?;
            }

            self.get_playlists()?;
        }

        self.set_legal_songs();
        self.close_popup();
        Ok(())
    }

    pub fn import_playlist_popup(&mut self) {
        self.show_popup(PopupType::Playlist(PlaylistAction::Import));
    }

    /// `stem`, numbered if a playlist already has it.
    fn free_name(&self, stem: &str) -> String {
        let mut name = stem.to_string();
        let mut copy = 2;
        while self.name_taken(&name) {
            name = format!("{stem} {copy}");
            copy += 1;
        }
        name
    }

    /// Fills the name field once the path points at a playlist file.
    pub(super) fn suggest_playlist_name(&mut self) {
        let stem = transfer::user_path(&self.get_popup_string())
            .and_then(|file| transfer::playlist_name(&file));
        let name = stem.map(|s| self.free_name(&s)).unwrap_or_default();

        self.popup.name.clear();
        self.popup.name.insert_str(name);
    }

    pub fn import_playlist(&mut self) -> Result<()> {
        let file = transfer::user_path(&self.get_popup_string())?;
        let stem = transfer::playlist_name(&file)?;
        let typed = self.popup.name.lines()[0].trim().to_string();
        let name = match typed.is_empty() {
            true => self.free_name(&stem),
            false => typed,
        };
        // The popup already says so, and stays open to fix it
        if self.name_taken(&name) {
            return Ok(());
        }

        let songs = self.library.get_songs_map();
        let matched = transfer::match_file(&file, songs, &self.db_worker)?;
        let (found, total) = (matched.ids.len(), matched.total());

        if found > 0 {
            let id = transfer::create_playlist(&mut self.db_worker, &name, matched.ids)?;
            self.get_playlists()?;
            self.rebuild_rows();
            self.select_by_key(&NodeKey::Playlist(id));
            self.set_legal_songs();
        }

        let summary = format!("Imported {found} of {total} {} from:", songs_word(total));
        let to = match found {
            0 => ("No playlist created", String::new()),
            _ => ("to ", name),
        };
        let mut missed = matched.missed;
        if matched.unreadable > 0 {
            missed.push(format!("{} unreadable rows", matched.unreadable));
        }

        self.show_popup(PopupType::Playlist(PlaylistAction::Done {
            title: "Import Playlist",
            summary,
            path: shown_path(&file),
            to: Some(to),
            missed,
        }));
        Ok(())
    }

    pub fn export_playlist_popup(&mut self) {
        let Some(playlist) = self.get_selected_playlist() else {
            return;
        };
        let file = transfer::default_file_name(&playlist.name);
        let path = std::env::current_dir()
            .map(|dir| dir.join(&file))
            .unwrap_or_else(|_| file.into());
        let path = strip_win_prefix(&path.to_string_lossy());

        self.show_prefilled(PopupType::Playlist(PlaylistAction::Export), &path);
    }

    /// Writes the export, asking first if a file is in the way.
    pub fn export_playlist(&mut self) -> Result<()> {
        let playlist = self
            .get_selected_playlist()
            .context("No playlist selected")?;
        let songs = playlist.get_tracklist();

        let file = match &self.popup.current {
            PopupType::Playlist(PlaylistAction::Overwrite(file)) => file.clone(),
            _ => {
                let typed = transfer::user_path(&self.get_popup_string())?;
                let file = transfer::export_path(typed, &playlist.name);
                transfer::check_format(&file)?;
                if file.is_file() {
                    self.show_popup(PopupType::Playlist(PlaylistAction::Overwrite(file)));
                    return Ok(());
                }
                file
            }
        };

        transfer::export(&file, &songs, &self.db_worker.get_song_paths()?)?;

        self.show_popup(PopupType::Playlist(PlaylistAction::Done {
            title: "Export Playlist",
            summary: format!("Exported {} {} to:", songs.len(), songs_word(songs.len())),
            path: shown_path(&file),
            to: None,
            missed: Vec::new(),
        }));
        Ok(())
    }
}

fn songs_word(count: usize) -> &'static str {
    match count {
        1 => "song",
        _ => "songs",
    }
}

fn shown_path(file: &Path) -> String {
    let full = std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
    strip_win_prefix(&full.to_string_lossy())
}
