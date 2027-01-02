use crate::ui::Pane;

pub struct HelpKey {
    pub label: &'static str,
    pub desc: &'static str,
}

pub struct HelpSection {
    pub title: &'static str,
    /// The pane these keys belong to, or none if they work everywhere.
    pub pane: Option<Pane>,
    pub keys: &'static [HelpKey],
}

const fn key(label: &'static str, desc: &'static str) -> HelpKey {
    HelpKey { label, desc }
}

const HELP: &[HelpSection] = &[
    HelpSection {
        title: "Songs",
        pane: Some(Pane::TrackList),
        keys: &[
            key("enter", "play"),
            key("q  Q", "queue / queue all"),
            key("a", "add to playlist"),
            key("aa", "add to the last playlist"),
            key("v  V", "select / select all"),
            key("ctrl+v", "clear selection"),
            key("s", "queue selection shuffled"),
            key("", "in the queue: shuffle it"),
            key("x", "remove (playlist, queue)"),
            key("J  K", "move down / up"),
            key("ctrl+a", "go to the song's album"),
            key("h  tab", "back to the library"),
        ],
    },
    HelpSection {
        title: "Library",
        pane: Some(Pane::SideBar),
        keys: &[
            key("enter", "open or fold"),
            key("l  h", "open / fold"),
            key("L", "unfold everything"),
            key("q  s", "queue / queue shuffled"),
            key("ctrl+h  ctrl+l", "change sorting"),
            key("c", "create playlist"),
            key("r  x", "rename / delete playlist"),
            key("i  e", "import / export playlist"),
        ],
    },
    HelpSection {
        title: "Search",
        pane: None,
        keys: &[
            key("enter", "browse results"),
            key("ctrl+h  ctrl+l", "change sorting"),
            key("esc", "close"),
        ],
    },
    HelpSection {
        title: "Playback",
        pane: None,
        keys: &[
            key("space", "play / pause"),
            key("n  p", "seek forward / back"),
            key("N  P", "seek further"),
            key("ctrl+n  ctrl+p", "next / previous song"),
            key("ctrl+s", "stop and clear the queue"),
            key("ctrl+r", "repeat"),
            key("+  -", "volume"),
        ],
    },
    HelpSection {
        title: "Moving around",
        pane: None,
        keys: &[
            key("j  k", "down / up"),
            key("d  u", "5 rows"),
            key("D  U", "50 rows"),
            key("g  G", "top / bottom"),
            key("7g  5j  3v", "go to 7, move 5, select 3"),
            key("=", "now playing"),
        ],
    },
    HelpSection {
        title: "Views",
        pane: None,
        keys: &[
            key("/", "search"),
            key("ctrl+q", "queue"),
            key("ctrl+t", "playlists"),
            key("f", "fullscreen"),
            key("m", "minimal mode"),
            key("M", "compact song list"),
            key("\\", "statistics"),
            key("`", "music folders"),
        ],
    },
    HelpSection {
        title: "Look",
        pane: None,
        keys: &[
            key("w", "next visualizer"),
            key("W O S B", "wave, scope, spectrum, bar"),
            key("{  }", "waveform smoothness"),
            key("[  ]", "sidebar width"),
            key("b", "borders"),
            key("<  >", "previous / next theme"),
            key("C", "pick a theme"),
            key("f6", "reload themes"),
        ],
    },
    HelpSection {
        title: "App",
        pane: None,
        keys: &[
            key("f5", "rescan library"),
            key("esc", "clear selection and search"),
            key("ctrl+c", "quit"),
        ],
    },
];

/// Every section, starting with the pane the guide was opened from.
pub fn help_sections(pane: &Pane) -> Vec<&'static HelpSection> {
    let mut sections: Vec<_> = HELP.iter().collect();
    sections.sort_by_key(|s| s.pane.as_ref() != Some(pane));
    sections
}
