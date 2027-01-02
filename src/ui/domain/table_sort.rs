use std::fmt::Display;

pub enum TableSort {
    Title,
    Artist,
    Album,
    Duration,
}

impl Display for TableSort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TableSort::Title => write!(f, "Title"),
            TableSort::Artist => write!(f, "Artist"),
            TableSort::Album => write!(f, "Album"),
            TableSort::Duration => write!(f, "Duration"),
        }
    }
}

impl TableSort {
    pub fn next(&self) -> Self {
        match self {
            TableSort::Title => TableSort::Artist,
            TableSort::Artist => TableSort::Album,
            TableSort::Album => TableSort::Duration,
            TableSort::Duration => TableSort::Title,
        }
    }
    pub fn prev(&self) -> Self {
        match self {
            TableSort::Title => TableSort::Duration,
            TableSort::Artist => TableSort::Title,
            TableSort::Album => TableSort::Artist,
            TableSort::Duration => TableSort::Album,
        }
    }
}
