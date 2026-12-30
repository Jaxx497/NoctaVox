use std::fmt::Display;

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum AlbumSort {
    Artist,
    Title,
    Year,
}

impl Display for AlbumSort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AlbumSort::Artist => write!(f, "Artist"),
            AlbumSort::Title => write!(f, "Title"),
            AlbumSort::Year => write!(f, "Year"),
        }
    }
}

impl PartialEq<AlbumSort> for &AlbumSort {
    fn eq(&self, other: &AlbumSort) -> bool {
        std::mem::discriminant(*self) == std::mem::discriminant(other)
    }
}

impl AlbumSort {
    pub fn next(&self) -> AlbumSort {
        match self {
            AlbumSort::Artist => AlbumSort::Title,
            AlbumSort::Title => AlbumSort::Year,
            AlbumSort::Year => AlbumSort::Artist,
        }
    }

    pub fn prev(&self) -> AlbumSort {
        match self {
            AlbumSort::Artist => AlbumSort::Year,
            AlbumSort::Title => AlbumSort::Artist,
            AlbumSort::Year => AlbumSort::Title,
        }
    }

    pub fn from_snapshot(s: &str) -> Self {
        // Older sessions saved the icon too.
        match s.split(' ').next_back().unwrap_or(s) {
            "Artist" => AlbumSort::Artist,
            "Title" => AlbumSort::Title,
            "Year" => AlbumSort::Year,
            _ => AlbumSort::Artist,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_and_new_sessions_load() {
        for sort in [AlbumSort::Artist, AlbumSort::Title, AlbumSort::Year] {
            assert!(AlbumSort::from_snapshot(&sort.to_string()) == sort);
            assert!(AlbumSort::from_snapshot(&format!("󰒿 {sort}")) == sort);
        }
    }
}
