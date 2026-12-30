//! Playlist import and export, shared by the command line and the player.

mod matching;
mod read;
mod write;

use crate::{SongMap, database::DbWorker, expand_tilde};
use anyhow::{Context, Result, anyhow, bail};
use std::path::{Path, PathBuf};

pub use write::export;

const UNSAFE_NAME_CHARS: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

#[derive(Debug)]
pub struct Matched {
    pub ids: Vec<u64>,
    pub missed: Vec<String>,
    pub unreadable: usize,
}

impl Matched {
    pub fn total(&self) -> usize {
        self.ids.len() + self.missed.len() + self.unreadable
    }
}

enum Format {
    Csv,
    M3u,
}

fn format_of(file: &Path) -> Result<Format> {
    let ext = file.extension().map(|e| e.to_ascii_lowercase());
    match ext.as_ref().and_then(|e| e.to_str()) {
        Some("csv") => Ok(Format::Csv),
        Some("m3u" | "m3u8") => Ok(Format::M3u),
        _ => bail!("Use a .m3u, .m3u8 or .csv file"),
    }
}

/// Fails unless `file` ends in an extension we can write, so no other file gets replaced.
pub fn check_format(file: &Path) -> Result<()> {
    format_of(file).map(drop)
}

/// A typed or dropped path, which may be quoted or start with `~`.
pub fn user_path(input: &str) -> Result<PathBuf> {
    let input = input.trim();
    let unquoted = ['"', '\'']
        .iter()
        .find_map(|&q| input.strip_prefix(q)?.strip_suffix(q))
        .unwrap_or(input);

    if unquoted.is_empty() {
        bail!("Type the path to a playlist file");
    }
    expand_tilde(unquoted)
}

/// The playlist name an imported file suggests.
pub fn playlist_name(file: &Path) -> Result<String> {
    format_of(file)?;
    if !file.is_file() {
        bail!("No file at {}", file.display());
    }
    file.file_stem()
        .map(|s| s.to_string_lossy().trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| anyhow!("The file has no name"))
}

pub fn default_file_name(playlist: &str) -> String {
    let safe: String = playlist
        .chars()
        .map(|c| match c.is_control() || UNSAFE_NAME_CHARS.contains(&c) {
            true => '_',
            false => c,
        })
        .collect();
    format!("{safe}.m3u")
}

/// Where to write when `typed` is a folder or leaves the extension off.
pub fn export_path(typed: PathBuf, playlist: &str) -> PathBuf {
    if typed.is_dir() {
        return typed.join(default_file_name(playlist));
    }

    // "Vol. 2" has a dot, but no extension
    let bare = typed.extension().is_none_or(|ext| {
        let ext = ext.to_string_lossy();
        ext.contains(' ') || ext.chars().all(|c| c.is_ascii_digit())
    });
    if !bare {
        return typed;
    }

    let mut file = typed.into_os_string();
    file.push(".m3u");
    file.into()
}

/// Finds the library song for each entry of a playlist file.
pub fn match_file(file: &Path, songs: &SongMap, db: &DbWorker) -> Result<Matched> {
    let (entries, unreadable) = match format_of(file)? {
        Format::Csv => read::read_csv(file),
        Format::M3u => read::read_m3u(file),
    }
    .with_context(|| format!("Could not read {}", file.display()))?;

    let (ids, missed) = matching::find(&entries, songs, &db.get_song_paths()?);
    Ok(Matched {
        ids,
        missed,
        unreadable,
    })
}

pub fn create_playlist(db: &mut DbWorker, name: &str, ids: Vec<u64>) -> Result<i64> {
    db.create_playlist(name.to_string())?;
    let id = db
        .build_playlists()?
        .keys()
        .find_map(|(id, n)| (n == name).then_some(*id))
        .ok_or_else(|| anyhow!("Could not create the playlist"))?;
    db.add_to_playlist_multi(ids, id)?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_and_names() {
        assert_eq!(user_path(" \"a b.m3u\" ").unwrap(), Path::new("a b.m3u"));
        assert_eq!(user_path("'a.csv'").unwrap(), Path::new("a.csv"));
        assert!(user_path("  ").is_err());

        assert_eq!(default_file_name("Vol. 2"), "Vol. 2.m3u");
        assert_eq!(default_file_name("AC/DC: best?"), "AC_DC_ best_.m3u");

        let export = |typed: &str| export_path(typed.into(), "Mix");
        assert_eq!(export("road"), Path::new("road.m3u"));
        assert_eq!(export("Vol. 2"), Path::new("Vol. 2.m3u"));
        assert_eq!(export("road.csv"), Path::new("road.csv"));
        assert_eq!(export("road.json"), Path::new("road.json"));
        let dir = std::env::temp_dir();
        assert_eq!(export_path(dir.clone(), "Mix"), dir.join("Mix.m3u"));

        assert!(format_of(Path::new("x.M3U8")).is_ok());
        assert!(format_of(Path::new("x.json")).is_err());
        assert!(format_of(Path::new("x.flac")).is_err());
    }
}
