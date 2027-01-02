use std::fmt::Display;

#[derive(Default, PartialEq, Eq, Clone)]
pub enum Mode {
    Power,
    #[default]
    Library,
    Fullscreen,
    Queue,
    Search,
    QUIT,
}

impl PartialEq<Mode> for &Mode {
    fn eq(&self, other: &Mode) -> bool {
        std::mem::discriminant(*self) == std::mem::discriminant(other)
    }
}

impl Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Mode::Power => write!(f, "Power"),
            Mode::Library => write!(f, "Library"),
            Mode::Fullscreen => write!(f, "Fullscreen"),
            Mode::Queue => write!(f, "Queue"),
            Mode::Search => write!(f, "Search"),
            Mode::QUIT => write!(f, "Quit"),
        }
    }
}

impl Mode {
    pub fn from_snapshot(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "power" => Mode::Power,
            "library" => Mode::Library,
            "queue" => Mode::Queue,
            "search" => Mode::Search,
            "quit" => Mode::QUIT,
            _ => Mode::Library,
        }
    }
}
