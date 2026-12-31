use serde::Deserialize;

#[derive(Deserialize)]
pub struct IconScheme {
    pub decorator: Option<String>,
    pub playing: Option<String>,
    pub paused: Option<String>,
    pub queued: Option<String>,
    pub repeat: Option<String>,
    pub upcoming: Option<String>,
    pub selected: Option<String>,
    pub expanded: Option<String>,
    pub collapsed: Option<String>,
    pub sort: Option<String>,
    pub albums: Option<String>,
    pub playlists: Option<String>,
    pub missing: Option<String>,
}
