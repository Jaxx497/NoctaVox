use super::{Format, format_of};
use crate::library::{SimpleSong, SongInfo};
use anyhow::{Context, Result};
use std::{collections::HashMap, fmt::Write, path::Path, sync::Arc};

/// Writes the whole file or nothing. Replaces an existing file, so ask first.
pub fn export(file: &Path, songs: &[Arc<SimpleSong>], paths: &HashMap<u64, String>) -> Result<()> {
    let songs = songs
        .iter()
        .map(|song| {
            let path = paths
                .get(&song.get_id())
                .context("A song is missing from the database. Refresh the library first")?;
            Ok((song, plain_path(path)))
        })
        .collect::<Result<Vec<_>>>()?;

    let contents = match format_of(file)? {
        Format::M3u => m3u(&songs)?.into_bytes(),
        Format::Csv => csv(&songs)?,
    };

    std::fs::write(file, contents).with_context(|| format!("Could not write {}", file.display()))
}

/// Windows paths are stored in their `\\?\` form, which other players may not read.
fn plain_path(path: &str) -> String {
    if let Some(share) = path.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{share}");
    }
    path.strip_prefix(r"\\?\").unwrap_or(path).to_string()
}

fn m3u(songs: &[(&Arc<SimpleSong>, String)]) -> Result<String> {
    let mut out = String::from("#EXTM3U\r\n");
    for (song, path) in songs {
        let (artist, title) = (song.get_artist(), song.get_title());
        let seconds = song.get_duration().as_secs_f32();
        write!(out, "#EXTINF:{seconds},{artist} - {title}\r\n{path}\r\n")?;
    }
    Ok(out)
}

fn csv(songs: &[(&Arc<SimpleSong>, String)]) -> Result<Vec<u8>> {
    let mut writer = csv::Writer::from_writer(Vec::new());
    writer.write_record(["Title", "Artist", "Album", "Duration", "Path"])?;
    for (song, path) in songs {
        writer.write_record([
            song.get_title(),
            song.get_artist(),
            song.get_album(),
            &song.get_duration().as_secs().to_string(),
            path,
        ])?;
    }
    Ok(writer.into_inner()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_prefixes() {
        assert_eq!(plain_path(r"\\?\C:\m\a.mp3"), r"C:\m\a.mp3");
        assert_eq!(plain_path(r"\\?\UNC\nas\m\a.mp3"), r"\\nas\m\a.mp3");
        assert_eq!(plain_path("/m/a.mp3"), "/m/a.mp3");
    }
}
