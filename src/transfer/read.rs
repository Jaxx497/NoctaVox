use anyhow::{Result, bail};
use std::{path::Path, time::Duration};

/// One line of a playlist file. Anything the file doesn't say is empty.
#[derive(Default, Debug)]
pub(super) struct Entry {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: Duration,
    pub path: String,
}

#[derive(Clone, Copy)]
enum Field {
    Title,
    Artist,
    Album,
    Seconds,
    Millis,
    Path,
}

impl Field {
    fn from_header(header: &str) -> Option<Field> {
        match header
            .trim_start_matches('\u{FEFF}')
            .trim()
            .to_lowercase()
            .as_str()
        {
            "title" | "track name" | "name" => Some(Field::Title),
            "artist" | "artists" | "artist name" | "artist name(s)" | "artist names" => {
                Some(Field::Artist)
            }
            "album" | "album name" => Some(Field::Album),
            "path" | "file" | "filename" | "location" => Some(Field::Path),
            "track duration (ms)" | "duration (ms)" | "duration_ms" | "length (ms)" => {
                Some(Field::Millis)
            }
            "duration" | "length" | "time" | "track duration" => Some(Field::Seconds),
            _ => None,
        }
    }
}

/// The entries, and how many rows could not be used.
pub(super) fn read_csv(input: &Path) -> Result<(Vec<Entry>, usize)> {
    let mut reader = csv::Reader::from_path(input)?;
    let columns: Vec<Option<Field>> = reader.headers()?.iter().map(Field::from_header).collect();

    if columns.iter().all(Option::is_none) {
        bail!("No known column headers. Use Title, Artist, Album, Duration or Path");
    }

    let mut entries = Vec::new();
    let mut unreadable = 0;
    for record in reader.records() {
        let Ok(record) = record else {
            unreadable += 1;
            continue;
        };

        let mut entry = Entry::default();
        for (field, value) in columns.iter().zip(record.iter()) {
            let number = || value.trim().parse::<u64>().unwrap_or_default();
            match field {
                Some(Field::Title) => entry.title = value.to_string(),
                Some(Field::Artist) => entry.artist = value.to_string(),
                Some(Field::Album) => entry.album = value.to_string(),
                Some(Field::Path) => entry.path = resolve_path(value, input.parent()),
                Some(Field::Seconds) => entry.duration = Duration::from_secs(number()),
                Some(Field::Millis) => entry.duration = Duration::from_millis(number()),
                None => {}
            }
        }

        match entry.path.is_empty() && entry.title.is_empty() {
            true => unreadable += 1,
            false => entries.push(entry),
        }
    }

    Ok((entries, unreadable))
}

pub(super) fn read_m3u(input: &Path) -> Result<(Vec<Entry>, usize)> {
    let raw = std::fs::read_to_string(input)?;

    let mut entries = Vec::new();
    let mut pending: Option<Entry> = None;

    for line in raw.trim_start_matches('\u{FEFF}').lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("#EXTINF:") {
            pending = Some(parse_extinf(rest));
        } else if !line.is_empty() && !line.starts_with('#') {
            let mut entry = pending.take().unwrap_or_default();
            entry.path = resolve_path(line, input.parent());
            entries.push(entry);
        }
    }

    Ok((entries, 0))
}

fn parse_extinf(rest: &str) -> Entry {
    let (seconds, label) = rest.split_once(',').unwrap_or((rest, ""));

    let duration = seconds
        .trim()
        .parse::<f32>()
        .ok()
        .and_then(|s| Duration::try_from_secs_f32(s).ok())
        .unwrap_or_default();

    let (artist, title) = label.split_once(" - ").unwrap_or(("", label));

    Entry {
        title: title.trim().to_string(),
        artist: artist.trim().to_string(),
        duration,
        ..Entry::default()
    }
}

/// Relative paths are relative to the playlist file.
fn resolve_path(line: &str, base: Option<&Path>) -> String {
    let path = Path::new(line);
    match base {
        Some(base) if !line.is_empty() && !path.is_absolute() => {
            base.join(path).to_string_lossy().into_owned()
        }
        _ => line.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extinf() {
        let e = parse_extinf("123.45,  Radiohead  -  Karma Police ");
        assert_eq!(
            (e.artist.as_str(), e.title.as_str()),
            ("Radiohead", "Karma Police")
        );
        assert!((e.duration.as_secs_f32() - 123.45).abs() < 1e-3);

        let e = parse_extinf("-1,Just a Title");
        assert_eq!((e.artist.as_str(), e.title.as_str()), ("", "Just a Title"));
        assert_eq!(e.duration, Duration::ZERO);
        assert_eq!(parse_extinf("nan,x").duration, Duration::ZERO);
    }

    #[test]
    fn relative_paths() {
        let base = std::env::temp_dir();
        let joined = resolve_path("song.flac", Some(&base));
        assert_eq!(Path::new(&joined), base.join("song.flac"));
        assert_eq!(resolve_path(&joined, Some(Path::new("other"))), joined);
        assert_eq!(resolve_path("", Some(&base)), "");
    }

    #[test]
    fn files() {
        let dir = std::env::temp_dir().join(format!("vox-read-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();

        let csv = dir.join("a.csv");
        std::fs::write(
            &csv,
            "\u{FEFF}Track Name,Artist Name(s),Duration (ms),Path\nSong,Band,61000,\n,,1,\n",
        )
        .unwrap();
        let (entries, unreadable) = read_csv(&csv).unwrap();
        assert_eq!((entries.len(), unreadable), (1, 1));
        assert_eq!(entries[0].title, "Song");
        assert_eq!(entries[0].duration, Duration::from_secs(61));
        assert_eq!(entries[0].path, "");

        let m3u = dir.join("a.m3u");
        std::fs::write(
            &m3u,
            "\u{FEFF}#EXTM3U\r\n#EXTINF:5,A - B\r\nx.mp3\r\ny.mp3\r\n",
        )
        .unwrap();
        let (entries, _) = read_m3u(&m3u).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].title, "B");
        assert_eq!(entries[1].title, "");

        std::fs::remove_dir_all(dir).unwrap();
    }
}
