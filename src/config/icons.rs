use serde::{Deserialize, de::IgnoredAny};

/// Left edge of the cursor and the sidebar rail. Fixed, not read from config or themes.
pub const CURSOR: &str = "▌";

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UserIcons {
    #[serde(default = "defaults::decorator")]
    pub decorator: String,
    #[serde(default = "defaults::playing")]
    pub playing: String,
    #[serde(default = "defaults::paused")]
    pub paused: String,
    #[serde(default = "defaults::queued")]
    pub queued: String,
    #[serde(default = "defaults::repeat")]
    pub repeat: String,
    #[serde(default = "defaults::upcoming")]
    pub upcoming: String,
    #[serde(default = "defaults::selected")]
    pub selected: String,
    #[serde(default = "defaults::expanded")]
    pub expanded: String,
    #[serde(default = "defaults::collapsed")]
    pub collapsed: String,
    #[serde(default = "defaults::sort")]
    pub sort: String,
    #[serde(default = "defaults::albums")]
    pub albums: String,
    #[serde(default = "defaults::playlists")]
    pub playlists: String,
    #[serde(default = "defaults::missing")]
    pub missing: String,
    /// No longer used, accepted so older config files still load
    #[serde(rename = "selector")]
    _selector: IgnoredAny,
}

impl UserIcons {
    pub const DECORATOR: &'static str = "✧";
    pub const PLAYING: &'static str = "♫";
    pub const PAUSED: &'static str = "󰏤";
    pub const QUEUED: &'static str = "";
    pub const REPEAT: &'static str = "";
    pub const UPCOMING: &'static str = "next";
    pub const SELECTED: &'static str = "󱕣";
    pub const EXPANDED: &'static str = "▾";
    pub const COLLAPSED: &'static str = "▸";
    pub const SORT: &'static str = "󰒿";
    pub const ALBUMS: &'static str = "󰀥";
    pub const PLAYLISTS: &'static str = "󰲸";
    pub const MISSING: &'static str = "󰀦";
}

impl Default for UserIcons {
    fn default() -> Self {
        Self {
            playing: defaults::playing(),
            paused: defaults::paused(),
            queued: defaults::queued(),
            repeat: defaults::repeat(),
            upcoming: defaults::upcoming(),
            selected: defaults::selected(),
            expanded: defaults::expanded(),
            collapsed: defaults::collapsed(),
            sort: defaults::sort(),
            albums: defaults::albums(),
            playlists: defaults::playlists(),
            missing: defaults::missing(),
            decorator: defaults::decorator(),
            _selector: IgnoredAny,
        }
    }
}

#[rustfmt::skip]
mod defaults {
    use crate::config::UserIcons;

    pub fn paused() ->   String { UserIcons::PAUSED.into() }
    pub fn queued() ->   String { UserIcons::QUEUED.into() }
    pub fn repeat() ->   String { UserIcons::REPEAT.into() }
    pub fn playing() ->  String { UserIcons::PLAYING.into() }
    pub fn upcoming() -> String { UserIcons::UPCOMING.into() }
    pub fn selected() -> String { UserIcons::SELECTED.into() }
    pub fn expanded() -> String { UserIcons::EXPANDED.into() }
    pub fn collapsed()-> String { UserIcons::COLLAPSED.into() }
    pub fn sort() ->     String { UserIcons::SORT.into() }
    pub fn albums() ->   String { UserIcons::ALBUMS.into() }
    pub fn playlists()-> String { UserIcons::PLAYLISTS.into() }
    pub fn missing() ->  String { UserIcons::MISSING.into() }
    pub fn decorator()-> String { UserIcons::DECORATOR.into() }
}

#[cfg(test)]
mod tests {
    use crate::config::UserConfig;

    #[test]
    fn old_selector_is_ignored() {
        let old = "[icons]\nselector = \"⮞\"\nplaying = \"x\"";
        assert_eq!(toml::from_str::<UserConfig>(old).unwrap().icons.playing, "x");
        assert!(toml::from_str::<UserConfig>("[icons]\nselectr = \"x\"").is_err());
    }
}
