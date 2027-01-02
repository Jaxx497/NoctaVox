use super::SimpleSong;
use std::sync::Arc;

#[derive(Clone)]
pub struct Album {
    pub id: i64,
    pub title: Arc<String>,
    pub artist: Arc<String>,
    pub year: Option<u32>,
    pub tracklist: Arc<[Arc<SimpleSong>]>,
}

impl Album {
    pub fn from_aa(id: i64, title: Arc<String>, artist: Arc<String>) -> Self {
        Album {
            id,

            title,
            artist,
            year: None,
            tracklist: Arc::new([]),
        }
    }

    pub fn get_tracklist(&self) -> Vec<Arc<SimpleSong>> {
        self.tracklist.to_vec()
    }

    pub fn display_title(&self) -> &str {
        match self.title.as_str() {
            "" => "[Unknown Album]",
            title => title,
        }
    }

    pub fn known_year(&self) -> Option<u32> {
        self.year.filter(|y| *y != 0)
    }

    pub fn get_album_artist(&self) -> &str {
        &self.artist
    }
}
