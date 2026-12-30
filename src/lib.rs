use anyhow::{Result, anyhow, bail};
use indexmap::IndexMap;
use nohash_hasher::BuildNoHashHasher;
use ratatui::crossterm::{
    QueueableCommand,
    cursor::MoveToColumn,
    style::Print,
    terminal::{Clear, ClearType},
};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, OnceLock},
    time::{Duration, UNIX_EPOCH},
};
use ui_state::UiState;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::{decompose_canonical, is_combining_mark};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};
use xxhash_rust::xxh3::xxh3_64;

pub mod app_core;
pub mod cli;
pub mod config;
pub mod database;
pub mod key_handler;
pub mod library;
pub mod media_controls;
pub mod playback;
pub mod player;
pub mod theme;
pub mod transfer;
pub mod tui;
pub mod ui_state;
pub mod visualization;

pub use cli::parse_args;
pub use config::UserConfig;
pub use database::Database;
pub use library::{Library, SimpleSong};
pub use playback::PlaybackSession;

use crate::config::GeneralConfig;

pub type SongMap = IndexMap<u64, Arc<SimpleSong>, BuildNoHashHasher<u64>>;

pub static USER_CONFIG: OnceLock<UserConfig> = OnceLock::new();
pub const TAP_CAPACITY: usize = 32_768;

pub fn user_config() -> &'static UserConfig {
    USER_CONFIG.get().expect("Failed to initialize user config")
}

pub fn gen_config() -> &'static GeneralConfig {
    &user_config().general
}

static CONFIG_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    let path = dirs::config_dir()
        .expect("Config folder not present on system!")
        .join("noctavox");
    fs::create_dir_all(&path).expect("Failed to create config directory");
    path
});

pub static THEME_DIR: LazyLock<PathBuf> = LazyLock::new(|| CONFIG_DIR.join("themes"));
pub static DB_PATH: LazyLock<PathBuf> = LazyLock::new(|| CONFIG_DIR.join("noctavox.db"));

pub fn reset_noctavox() -> anyhow::Result<()> {
    print!("If you want to erase the database, type RESET: ");

    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    if matches!(input.trim(), "RESET") {
        std::fs::remove_file(&*DB_PATH)?;
        println!("Database deleted. NoctaVox reset complete")
    } else {
        println!("Reset aborted")
    }

    Ok(())
}

/// Create a hash based on...
///  - date of last modification (millis)
///  - file size (bytes)
///  - path as str as bytes
pub fn calculate_signature<P: AsRef<Path>>(path: P) -> anyhow::Result<u64> {
    let metadata = fs::metadata(&path)?;

    let last_mod = metadata.modified()?.duration_since(UNIX_EPOCH)?.as_millis() as i64;
    let size = metadata.len();

    let mut data = Vec::with_capacity(path.as_ref().as_os_str().len() + 16);

    data.extend_from_slice(path.as_ref().as_os_str().as_encoded_bytes());
    data.extend_from_slice(&last_mod.to_le_bytes());
    data.extend_from_slice(&size.to_le_bytes());

    Ok(xxh3_64(&data))
}

pub enum DurationStyle {
    Clean,
    CleanMillis,
    Compact,
    CompactMillis,
}

pub fn get_readable_duration(duration: Duration, style: DurationStyle) -> String {
    let mut secs = duration.as_secs();
    let millis = duration.subsec_millis() % 100;
    let hours = secs / 3600;
    let mins = (secs % 3600) / 60;
    secs %= 60;

    match style {
        DurationStyle::Clean => match hours {
            0 => match mins {
                0 => format!("{secs:02}s"),
                _ => format!("{mins}m {secs:02}s"),
            },
            _ => format!("{hours}h {mins}m"),
        },
        DurationStyle::CleanMillis => match hours {
            0 => match mins {
                0 => format!("{secs:02}s {millis:03}ms"),
                _ => format!("{mins}m {secs:02}sec {millis:02}ms"),
            },
            _ => format!("{hours}h {mins}m {secs:02}sec {millis:02}ms"),
        },
        DurationStyle::Compact => match hours {
            0 => format!("{mins}:{secs:02}"),
            _ => format!("{hours}:{mins:02}:{secs:02}"),
        },
        DurationStyle::CompactMillis => match hours {
            0 => format!("{mins}:{secs:02}.{millis:02}"),
            _ => format!("{hours}:{mins:02}:{secs:02}.{millis:02}"),
        },
    }
}

fn truncate_with_ellipsis(s: &str, limit: usize) -> String {
    match s.width() > limit {
        true => {
            truncate_at_last_space(s, limit.saturating_sub(1))
                .trim_end_matches([' ', ',', ':', '('])
                .to_string()
                + "…"
        }
        false => s.to_string(),
    }
}

fn truncate_at_last_space(s: &str, limit: usize) -> String {
    if s.width() <= limit {
        return s.to_string();
    }

    let mut used = 0;
    let mut byte_limit = s.len();
    for (i, ch) in s.char_indices() {
        let w = UnicodeWidthChar::width(ch).unwrap_or(0);
        if used + w > limit {
            byte_limit = i;
            break;
        }
        used += w;
    }

    match s[..byte_limit].rfind(' ') {
        Some(last_space) => s[..last_space].to_string(),
        None => {
            let char_boundary = s[..byte_limit]
                .char_indices()
                .map(|(i, _)| i)
                .next_back()
                .unwrap_or(0);

            s[..char_boundary].to_string()
        }
    }
}

/// Lowercase, without accents or punctuation, and which char each byte came from.
pub(crate) fn fold(s: &str) -> (String, Vec<u32>) {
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

pub fn normalize_metadata_str(s: &str) -> String {
    s.nfc()
        .filter(|c| match c {
            '\0' | '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{00AD}' | '\u{2028}' | '\u{2029}' => {
                false
            }
            '\n' | '\t' => true,
            c if c.is_control() => false,
            _ => true,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

pub fn strip_win_prefix(path: &str) -> String {
    let path_str = path.to_string();
    path_str
        .strip_prefix(r"\\?\")
        .unwrap_or(&path_str)
        .to_string()
}

pub fn overwrite_line(message: &str) -> Result<()> {
    let mut stdout = std::io::stdout();
    stdout
        .queue(MoveToColumn(0))?
        .queue(Clear(ClearType::CurrentLine))?
        .queue(Print(message))?;

    stdout.flush()?;
    Ok(())
}

pub fn expand_tilde<P: AsRef<Path>>(path: P) -> Result<PathBuf> {
    let path = path.as_ref();
    let path_str = path.to_string_lossy();

    if !path_str.starts_with('~') {
        return Ok(path.to_path_buf());
    }

    if path_str == "~" {
        bail!("That would add everything in your home folder\nadd a folder inside it instead");
    }

    if path_str.starts_with("~") || path_str.starts_with("~\\") {
        let home = dirs::home_dir().ok_or_else(|| anyhow!("Could not find your home folder"))?;
        return Ok(home.join(&path_str[2..]));
    }

    Err(anyhow!("Could not read that path"))
}

pub fn get_random_playlist_idea() -> &'static str {
    use rand::seq::IndexedRandom;

    match PLAYLIST_IDEAS.choose(&mut rand::rng()) {
        Some(s) => s,
        None => "",
    }
}

const PLAYLIST_IDEAS: [&str; 46] = [
    "A Lantern in the Dark",
    "A Map Without Places",
    "After the Rain Ends",
    "Background Music for Poor Decisions",
    "Beats Me, Literally",
    "Certified Hood Classics (But It’s Just Me Singing)",
    "Chordially Yours",
    "Clouds Made of Static",
    "Coffee Shop Apocalypse",
    "Ctrl Alt Repeat",
    "Dancing on the Edge of Stillness",
    "Drifting Into Tomorrow",
    "Echoes Between Stars",
    "Existential Karaoke",
    "Fragments of a Dream",
    "Frequencies Between Worlds",
    "Ghosts of Tomorrow’s Sunlight",
    "Horizons That Never End",
    "I Liked It Before It Was Cool",
    "In Treble Since Birth",
    "Key Changes and Life Changes",
    "Liminal Grooves",
    "Low Effort High Vibes",
    "Major Minor Issues",
    "Melancholy But Make It Funky",
    "Microwave Symphony",
    "Midnight Conversations",
    "Music to Stare Dramatically Out the Window To",
    "Neon Memories in Sepia",
    "Note to Self",
    "Notes From Another Dimension",
    "Off-Brand Emotions™",
    "Rhythm & Clues",
    "Sharp Notes Only",
    "Silence Speaks Louder",
    "Songs Stuck Between Pages",
    "Songs That Owe Me Rent",
    "Soundtrack for Imaginary Films",
    "Tempo Tantrums",
    "Temporary Eternity",
    "The Shape of Sound to Come",
    "The Weight of Quiet",
    "Untranslatable Feelings",
    "Vinyl Countdown",
    "Waiting for the Beat to Drop (Forever)",
    "When the World Pauses",
];
