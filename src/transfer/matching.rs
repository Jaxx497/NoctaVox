use super::read::Entry;
use crate::{
    SongMap, fold,
    library::{SimpleSong, SongInfo},
};
use std::{borrow::Cow, collections::HashMap, path::Path, sync::Arc};

/// How close two lengths must be, as shorter over longer.
const NEAR: f32 = 0.95;
const SAME: f32 = 0.99;

struct Tags {
    title: String,
    artist: String,
    album: String,
    seconds: f32,
}

impl Tags {
    fn new(title: &str, artist: &str, album: &str, seconds: f32, strip: bool) -> Tags {
        let clean = |s| {
            let s = match strip {
                true => strip_labels(s),
                false => Cow::Borrowed(s),
            };
            fold(&s).0
        };
        Tags {
            title: clean(title),
            artist: clean(artist),
            album: clean(album),
            seconds,
        }
    }

    fn of_entry(e: &Entry, strip: bool) -> Tags {
        let seconds = e.duration.as_secs_f32();
        Tags::new(&e.title, &e.artist, &e.album, seconds, strip)
    }

    fn of_song(s: &Arc<SimpleSong>, strip: bool) -> Tags {
        let (title, artist, album) = (s.get_title(), s.get_artist(), s.get_album());
        Tags::new(title, artist, album, s.get_duration_f32(), strip)
    }

    /// `None` if `song` isn't a match, otherwise higher is better.
    fn score(&self, song: &Tags) -> Option<u8> {
        if self.title.is_empty() || self.title != song.title {
            return None;
        }

        let artist = !self.artist.is_empty() && self.artist == song.artist;
        let album = !self.album.is_empty() && self.album == song.album;
        let length = match (self.seconds, song.seconds) {
            (a, b) if a > 0.0 && b > 0.0 => a.min(b) / a.max(b),
            _ => 0.0,
        };

        let qualifies =
            artist || (album && length >= NEAR) || (self.artist.is_empty() && length >= SAME);

        let length_score = match length {
            r if r >= SAME => 20,
            r if r >= NEAR => 10,
            _ => 0,
        };
        qualifies.then_some(15 * artist as u8 + 15 * album as u8 + length_score)
    }
}

fn best(wanted: &Tags, library: &[(u64, Tags)]) -> Option<u64> {
    library
        .iter()
        .filter_map(|(id, song)| Some((wanted.score(song)?, *id)))
        .max_by_key(|(score, _)| *score)
        .map(|(_, id)| id)
}

/// The song ids in file order, and a label for each entry that wasn't found.
pub(super) fn find(
    entries: &[Entry],
    songs: &SongMap,
    paths: &HashMap<u64, String>,
) -> (Vec<u64>, Vec<String>) {
    let by_path: HashMap<&str, u64> = paths.iter().map(|(id, p)| (p.as_str(), *id)).collect();
    let tags = |strip| -> Vec<(u64, Tags)> {
        songs
            .iter()
            .map(|(id, s)| (*id, Tags::of_song(s, strip)))
            .collect()
    };
    let (mut exact, mut stripped) = (None, None);

    let mut ids = Vec::new();
    let mut missed = Vec::new();
    for entry in entries {
        let canon = Path::new(&entry.path)
            .canonicalize()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| entry.path.clone());

        let found = by_path
            .get(canon.as_str())
            .copied()
            .filter(|id| songs.contains_key(id))
            .or_else(|| {
                let library = exact.get_or_insert_with(|| tags(false));
                best(&Tags::of_entry(entry, false), library)
            })
            .or_else(|| {
                let library = stripped.get_or_insert_with(|| tags(true));
                best(&Tags::of_entry(entry, true), library)
            });

        match found {
            Some(id) => ids.push(id),
            None => missed.push(label(entry)),
        }
    }

    (ids, missed)
}

fn label(e: &Entry) -> String {
    match (e.artist.is_empty(), e.title.is_empty()) {
        (false, false) => format!("{} - {}", e.artist, e.title),
        (true, false) => e.title.clone(),
        _ => Path::new(&e.path)
            .file_name()
            .map_or_else(|| e.path.clone(), |n| n.to_string_lossy().into_owned()),
    }
}

/// "Remastered", "2011 Remaster", "feat. X": labels that don't make it a different recording.
fn is_label(text: &str) -> bool {
    let text = text.to_lowercase();
    let words: Vec<&str> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();

    if matches!(words.first(), Some(&("feat" | "ft" | "featuring"))) {
        return true;
    }

    let remaster = |w: &&str| matches!(*w, "remaster" | "remastered");
    let filler = |w: &&str| {
        matches!(*w, "version" | "edition" | "digital")
            || (w.len() == 4 && w.bytes().all(|b| b.is_ascii_digit()))
    };
    words.iter().any(remaster) && words.iter().all(|w| remaster(w) || filler(w))
}

fn strip_labels(s: &str) -> Cow<'_, str> {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(start) = rest.find(['(', '[']) {
        let close = if rest[start..].starts_with('(') {
            ')'
        } else {
            ']'
        };
        let Some(end) = rest[start..].find(close).map(|len| start + len) else {
            break;
        };
        out.push_str(&rest[..start]);
        if !is_label(&rest[start + 1..end]) {
            out.push_str(&rest[start..=end]);
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);

    if let Some((head, tail)) = out.rsplit_once(" - ")
        && is_label(tail)
    {
        out.truncate(head.len());
    }

    let lower = out.to_ascii_lowercase();
    if let Some(at) = [" feat. ", " ft. "]
        .iter()
        .filter_map(|m| lower.find(m))
        .min()
    {
        out.truncate(at);
    }

    match out == s {
        true => Cow::Borrowed(s),
        false => Cow::Owned(out),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(title: &str, artist: &str, album: &str, seconds: f32) -> Tags {
        Tags::new(title, artist, album, seconds, false)
    }

    #[test]
    fn rule() {
        let song = tags("Karma Police", "Radiohead", "OK Computer", 261.0);
        let matches = |t, ar, al, s| tags(t, ar, al, s).score(&song).is_some();

        assert!(matches("karma police", "Radiohead", "", 0.0));
        assert!(matches("Karma Police", "", "", 261.0));
        assert!(matches("Karma Police", "Other", "OK Computer", 250.0));

        assert!(!matches("Karma Police", "", "", 250.0));
        assert!(!matches("Karma Police", "Other", "", 261.0));
        assert!(!matches("Karma Police", "Other", "OK Computer", 200.0));
        assert!(!matches("Lucky", "Radiohead", "OK Computer", 261.0));
        assert!(!matches("", "Radiohead", "OK Computer", 261.0));
    }

    #[test]
    fn closest_copy_wins() {
        let library = vec![
            (1, tags("Song", "Band", "Hits", 300.0)),
            (2, tags("Song", "Band", "Debut", 200.0)),
            (3, tags("Song", "Cover Band", "Debut", 200.0)),
        ];
        assert_eq!(
            best(&tags("Song", "Band", "Debut", 200.0), &library),
            Some(2)
        );
    }

    #[test]
    fn labels() {
        let strip = |s| fold(&strip_labels(s)).0;
        assert_eq!(strip("Karma Police - Remastered"), "karma police");
        assert_eq!(strip("Karma Police - 2011 Remaster"), "karma police");
        assert_eq!(strip("Karma Police (Remastered 2011)"), "karma police");
        assert_eq!(strip("Song [Digital Remaster]"), "song");
        assert_eq!(strip("Song (feat. Someone) - Remastered"), "song");
        assert_eq!(strip("Song feat. Someone"), "song");

        assert_eq!(strip("Song - Live"), "song live");
        assert_eq!(strip("Song (Acoustic)"), "song acoustic");
        assert_eq!(strip("Song (Live, Remastered)"), "song live remastered");
        assert_eq!(strip("A Feat of Strength"), "a feat of strength");
    }
}
