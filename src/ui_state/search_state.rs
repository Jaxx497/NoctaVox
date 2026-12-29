use super::{Pane, UiState};
use crate::library::{SimpleSong, SongInfo};
use ratatui::{crossterm::event::KeyEvent, style::Style};
use ratatui_textarea::{TextArea, WrapMode};
use rayon::prelude::*;
use std::{collections::HashMap, ops::Range, sync::Arc};
use unicode_normalization::char::{decompose_canonical, is_combining_mark};

const MATCH_LIMIT: usize = 1024;

struct Hit {
    range: Range<usize>,
    near: bool,
}

#[derive(Default)]
pub struct MatchSpans {
    pub title: Vec<u32>,
    pub artist: Vec<u32>,
    pub album: Vec<u32>,
}

pub struct SearchState {
    pub input: TextArea<'static>,
    pub(super) match_spans: HashMap<u64, MatchSpans>,
}

impl SearchState {
    pub fn new() -> Self {
        let mut input = TextArea::default();
        input.set_wrap_mode(WrapMode::None);
        input.set_cursor_line_style(Style::default());

        SearchState {
            input,
            match_spans: HashMap::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.get().len()
    }

    pub fn is_ready(&self) -> bool {
        self.len() > 1
    }

    pub fn get(&self) -> &str {
        &self.input.lines()[0]
    }

    pub fn get_widget_mut(&mut self) -> &mut TextArea<'static> {
        &mut self.input
    }
}

impl UiState {
    // Every word of the query has to appear in the title, artist, or album,
    // give or take one letter. Those near misses go below the exact matches.
    // Results are ordered by where and how closely they match. Title matches
    // are then sorted by title, and the rest by artist, album, and track.
    pub(crate) fn filter_songs_by_search(&mut self) {
        let (query, _) = fold(self.search.get());
        let words: Vec<&str> = query.split_whitespace().collect();

        self.search.match_spans.clear();
        self.legal_songs.clear();

        if words.is_empty() {
            return;
        }

        let songs = self.library.get_all_songs();
        let mut found: Vec<_> = songs
            .par_iter()
            .filter_map(|song| {
                let fields = song
                    .search_text
                    .get_or_init(|| fields(song).map(|f| fold(f).0));
                let (rank, by_title) = rank(fields, &query, &words)?;
                let [title, artist, album] = fields;
                let name = by_title.then_some(title);
                let track = (artist, album, song.disc_no, song.track_no, title);
                Some(((rank, !by_title, name, track), song))
            })
            .collect();

        found.par_sort_by(|a, b| a.0.cmp(&b.0));
        found.truncate(MATCH_LIMIT);

        for (_, song) in found {
            let spans = match_spans(song, &query, &words);
            self.search.match_spans.insert(song.get_id(), spans);
            self.legal_songs.push(Arc::clone(song));
        }
    }

    pub fn send_search(&mut self) {
        match !self.legal_songs.is_empty() {
            true => self.set_pane(Pane::TrackList),
            false => self.soft_reset(),
        }
    }

    pub fn process_search(&mut self, k: KeyEvent) {
        self.search.input.input(k);
        self.set_legal_songs();
        match self.legal_songs.is_empty() {
            true => self.nav.table_pos.select(None),
            false => self.nav.table_pos.select(Some(0)),
        }
    }

    pub fn get_match_spans(&self, song_id: u64) -> Option<&MatchSpans> {
        self.search.match_spans.get(&song_id)
    }
}

fn fields(song: &SimpleSong) -> [&str; 3] {
    [song.get_title(), song.get_artist(), song.get_album()]
}

/// Lower is better, and whether it's a title match. `None` if any word is missing.
fn rank(fields: &[String; 3], query: &str, words: &[&str]) -> Option<(usize, bool)> {
    let mut near_words = 0;
    let mut in_title = true;
    for word in words {
        let (near, field) = (0..3)
            .filter_map(|i| Some((find(&fields[i], word).first()?.near, i)))
            .min()?;
        near_words += near as usize;
        in_title &= field == 0;
    }

    if near_words > 0 {
        return Some((9 + near_words, in_title));
    }

    let rank = match fields.each_ref().map(|f| closeness(f, query)) {
        [0, _, _] => 0,
        [1, _, _] => 1,
        [_, 0, _] => 2,
        [_, _, 0] => 3,
        [title @ 2..=4, _, _] => title as usize + 2,
        [_, 1..=4, _] => 7,
        [_, _, 1..=4] => 8,
        _ => 9,
    };
    Some((rank, in_title && !matches!(rank, 2 | 3 | 7 | 8)))
}

/// 0 for the whole field, 1 and 2 if it starts with the query, 3 and 4 if a later word does.
fn closeness(field: &str, query: &str) -> u8 {
    let padded = format!(" {field} ");
    let whole_words = format!(" {query} ");
    match field {
        _ if field == query => 0,
        _ if padded.starts_with(&whole_words) => 1,
        _ if field.starts_with(query) => 2,
        _ if padded.contains(&whole_words) => 3,
        _ if padded.contains(&whole_words[..=query.len()]) => 4,
        _ => 5,
    }
}

fn find(field: &str, word: &str) -> Vec<Hit> {
    let starts_word = |i: usize| i == 0 || field.as_bytes()[i - 1] == b' ';

    let exact: Vec<Hit> = field
        .match_indices(word)
        .filter(|(i, _)| word.len() > 2 || starts_word(*i))
        .map(|(i, _)| Hit {
            range: i..i + word.len(),
            near: false,
        })
        .collect();

    if !exact.is_empty() {
        return exact;
    }

    let mut start = 0;
    let mut hits = Vec::new();
    for other in field.split(' ') {
        if let Some(len) = near_miss(word, other) {
            hits.push(Hit {
                range: start..start + len,
                near: true,
            });
        }
        start += other.len() + 1;
    }
    hits
}

/// How much of `other` matches if `word` is missing a letter or has two swapped.
/// The first letter has to be right.
fn near_miss(word: &str, other: &str) -> Option<usize> {
    let same: usize = word
        .chars()
        .zip(other.chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();

    if same == 0 || word.chars().count() < 3 {
        return None;
    }

    let mut typed = word[same..].chars();
    let mut actual = other[same..].chars();

    let skipped = actual.next()?;
    if actual.as_str().starts_with(typed.as_str()) {
        return Some(skipped.len_utf8() + word.len());
    }

    let swapped = typed.next() == actual.next() && typed.next() == Some(skipped);
    (swapped && actual.as_str().starts_with(typed.as_str())).then_some(word.len())
}

fn match_spans(song: &SimpleSong, query: &str, words: &[&str]) -> MatchSpans {
    let folded = fields(song).map(fold);
    let phrase = folded.iter().any(|(field, _)| field.contains(query));
    let wanted = if phrase { &[query][..] } else { words };

    let mut spans: [Vec<u32>; 3] = Default::default();
    for word in wanted {
        let hits = folded.each_ref().map(|(field, _)| find(field, word));
        let exact = hits.iter().flatten().any(|hit| !hit.near);

        for (i, hits) in hits.into_iter().enumerate() {
            let origins = &folded[i].1;
            for hit in hits.into_iter().filter(|hit| !(exact && hit.near)) {
                spans[i].extend(origins[hit.range.start]..=origins[hit.range.end - 1]);
            }
        }
    }

    let [title, artist, album] = spans.map(|mut span| {
        span.sort_unstable();
        span.dedup();
        span
    });

    MatchSpans {
        title,
        artist,
        album,
    }
}

/// Lowercase, without accents or punctuation, and which char each byte came from.
fn fold(s: &str) -> (String, Vec<u32>) {
    let mut folded = String::with_capacity(s.len());
    let mut origins = Vec::with_capacity(s.len());
    let symbols_only = !s.chars().any(char::is_alphanumeric);

    for (i, c) in s.chars().enumerate() {
        decompose_canonical(c, |d| match d {
            '\'' | '’' | '.' if !symbols_only => (),
            _ if is_combining_mark(d) => (),
            _ if d.is_alphanumeric() || (symbols_only && !d.is_whitespace()) => {
                for lower in d.to_lowercase() {
                    folded.push(lower);
                    origins.resize(folded.len(), i as u32);
                }
            }
            _ if folded.is_empty() || folded.ends_with(' ') => (),
            _ => {
                folded.push(' ');
                origins.push(i as u32);
            }
        });
    }

    let len = folded.trim_end().len();
    folded.truncate(len);
    origins.truncate(len);
    (folded, origins)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn search(query: &str, song: [&str; 3]) -> Option<usize> {
        let query = fold(query).0;
        let words: Vec<&str> = query.split_whitespace().collect();
        rank(&song.map(|f| fold(f).0), &query, &words).map(|(rank, _)| rank)
    }

    #[test]
    fn matching() {
        let isaac = [
            "Enmity of the Dark Lord (Binding of Isaac) Guitar Cover",
            "FamilyJules7x",
            "Year 2",
        ];
        assert_eq!(search("Binding", isaac), Some(5));
        assert_eq!(search("cover year isaac", isaac), Some(9));
        assert_eq!(search("dont", ["Don’t Stop", "", ""]), Some(1));
        assert_eq!(search("am", ["Gamma", "", ""]), None);
        assert_eq!(search("÷", ["Perfect", "Ed Sheeran", "÷"]), Some(3));
        assert_eq!(search("beyonce", ["", "Beyoncé", ""]), Some(2));
        assert_eq!(search("Beyoncé", ["", "Beyonce", ""]), Some(2));

        let hot = |title| search("hot", [title, "", ""]);
        assert!(hot("Hot") < hot("Hot Thoughts"));
        assert!(hot("Hot Thoughts") < hot("Hotel California"));
        assert!(hot("Hotel California") < hot("Comin' In Hot"));
        assert!(hot("Comin' In Hot") < hot("Heartbreak Hotel"));
        assert!(hot("Heartbreak Hotel") < hot("Host"));
    }

    #[test]
    fn near_misses() {
        assert_eq!(near_miss("bnding", "binding"), Some(7));
        assert_eq!(near_miss("bidning", "binding"), Some(7));
        assert_eq!(near_miss("bnd", "binding"), Some(4));
        assert_eq!(near_miss("strokse", "strokes"), Some(7));
        assert_eq!(near_miss("мосвка", "москва"), Some("москва".len()));

        assert_eq!(near_miss("bnding", "ending"), None);
        assert_eq!(near_miss("bimding", "binding"), None);
        assert_eq!(near_miss("mnlght", "moonlight"), None);
        assert_eq!(near_miss("hto", "h"), None);
        assert_eq!(near_miss("bd", "bad"), None);
    }
}
