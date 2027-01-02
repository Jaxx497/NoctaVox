<div align="center">
<h1>NoctaVox
</h1>

[![Crates.io Version](https://img.shields.io/crates/v/noctavox?labelColor=444&color=A3079C)](https://crates.io/crates/noctavox)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![](https://img.shields.io/badge/Built_With-Ratatui-000?logo=ratatui&logoColor=fff&labelColor=444&color=fff)](https://ratatui.rs) 

**A lightweight, Rust-powered TUI music player designed for local libraries and
terminal workflows.** 
</div>

![noctavox.gif](./docs/header.gif)

## Features

- Gapless playback
- Queue support
- Playlist management
- Import/Export Playlists (M3U and CSV)
- ReplayGain support
- Multi-format audio ```mp3, m4a, wav, flac, ogg, opus, aiff, alac, webm```
- Live library reloading
- Custom theming with hot reload
- Vim-inspired key-bindings
- Single track loop mode
- Minimal-view mode (pictured below)
- Smart search matches against title, album and artist
- Waveform, oscilloscope, and spectrum visualizations
- Integration with system media controls\
- **No external dependencies required!**

## Installation

##### Prebuilt binaries are available on the [releases page](https://github.com/Jaxx497/NoctaVox/releases).

#### Cargo *(recommended)*
```bash
cargo install noctavox --locked 
```

#### Build Git Version

```bash
git clone https://github.com/Jaxx497/noctavox/
cd noctavox

# Run directly (use the release flag for best audio experience)
cargo run --release 

# Or install globally
cargo install --path .

# and run with the vox command:
vox
```

		
> **Building on Linux** \
> Ensure you have the proper dev dependencies installed. 

```bash
# Arch
pacman -S alsa-lib pkgconf

# Ubuntu
apt install libasound2-dev pkg-config

# Use the equivalent for your distro
```
		
## Quick Start

Upon the first launch, NoctaVox will prompt the user to set up a root directory
to scan. Roots can be added or removed from this menu at anytime via the `` `
`` or `~` (backtick and tilde) keys.

**Navigation (Scrolling):** `j` `k` or vertical arrow keys  
**Navigation (Panes):** `h` `l` or horizontal arrow keys  
**Playback:** `Space` to toggle playback, `Enter` to play  
**Seeking:** `n` +5 secs, `p` -5 secs  
**Search:** `/`  
**Add to queue**: `q`  
**Reload library:** `F5` or `Ctrl`+`u`  
**Reload theme:** `F6`  
**Toggle minimal mode:** `m`  
**Keymap guide:** `?`

See the complete [keymap documentation](./docs/keymaps.md) for much more

## Theming

![themes.png](./docs/themes.png)

NoctaVox contains a simple and easy to learn theming engine. The most recent
specification for custom theming can be found by refering to the [theme
specification](./docs/themes.md). 

For those who want some premade themes, several are available in this
repository. You can copy them over from
[./docs/theme_examples/](), or with the get-themes script. 
 
> [!WARNING]
> Always verify scripts before running them on your machine!

##### Linux / macOS
```bash
curl -fsSL https://raw.githubusercontent.com/Jaxx497/NoctaVox/master/scripts/get-themes.sh | sh
```

##### Windows Powershell
```powershell
irm https://raw.githubusercontent.com/Jaxx497/NoctaVox/master/scripts/get-themes.ps1 | iex
``` 

## Config

NoctaVox allows for global configuration adjustments. This is an in-progress
feature, expect breakage. To adjust the configurations, edit the `config.toml`
file auto-generated inside of `$CONFIG/noctavox/`

Omit any non-required field to fallback on the default — you only need to list
what you're changing. Values outside a field's accepted range are clamped
rather than rejected (`framerate = 9999` becomes `360`).

> [!WARNING]
> As of NoctaVox 0.4.0, the `selector` field is no longer supported. If it's in
> your config, please remove that line.

```toml
[general]
framerate = 120         # INTEGER | accepts values from 20 to 360 
                        # default: 60 | recommended: monitor hz

seek_small = 5          # INTEGER or FLOAT | `n` seek step, in seconds
                        # default = 5.0 | clamps from 0.5 to 3600.0

seek_large = 30.0       # INTEGER or FLOAT | `N` seek step, in seconds
                        # default = 30.0 | clamps from 0.5 to 3600.0

update_on_start = true  # BOOLEAN | auto-update library NoctaVox fires up
                        # default: true

auto_resume = false     # BOOLEAN | if a track was playing when shutdown, resume playback on startup
                        # default: false

history_capacity = 64   # INTEGER | Number of songs history table in db holds
                        # default: 64 | clamps from 8 to 1024

replay_gain = "off"     # STRING | enables reading of ReplayGain tags, specifies which tag to prioritize 
                        # default: "off" | accepts [ "track" | "album" | "off" ]

broadcast = false       # BOOLEAN | enable broadcast features for custom scrobbling/Discord RP addons
                        # default: false

[icons]                   # Override the default glyphs used throughout the UI.
                          # Every field is optional; themes may override these
                          # per-theme via their own [icons] section.
playing = "\u266B"        # Now-playing marker (♫)
paused = "\U000F03E4"     # Paused marker
queued = "\uF2C4"         # Queued-track marker
repeat = "\uF0B6"         # Repeat indicator
upcoming = "next"         # Label for the next song, text or an icon
selected = "\U000F1563"   # Multi-select marker
decorator = "\u2727"      # Decorative glyph (✧)
expanded = "\u25BE"       # Sidebar header, expanded (▾)
collapsed = "\u25B8"      # Sidebar header, collapsed (▸)
sort = "\U000F04BF"       # Album sort marker
albums = "\U000F0025"     # Stands in for "Library › Albums" when space is tight
playlists = "\U000F0CB8"  # Stands in for "Library › Playlists" when space is tight
missing = "\U000F0026"    # Marks songs whose folder can't be reached
```

Icons resolve in three tiers: a theme's `[icons]` section wins, then your
`config.toml` `[icons]`, then the built-in default. Omit any field to fall
through to the next tier.

> [!TIP]
> Some default icons are Nerd Font glyphs. If they render as tofu boxes, either
> switch your terminal to a patched font or use plain ones instead. (Full words
> and multi-character icons are legal)
> ```toml
> [icons]
> paused = "‖"
> queued = "+"
> repeat = "↻"
> selected = "*"
> sort = "↓"
> albums = "Albums"
> playlists = "Playlists"
> missing = "!"
> ```

> [!WARNING]
> A mistyped field name or a wrong-typed value invalidates the **entire**
> `config.toml`, not just the offending line — NoctaVox falls back to the
> default config values and reports the parse error in the buffer line on
> launch. So if a setting you changed appears to have no effect, check for a
> typo in the file. Theme files differ here: unknown keys in a theme are
> ignored, never fatal.


## Importing and Exporting Playlists

> [!NOTE]
> Importing and exporting are no longer addon functions, they're built in
> directly. The interactive cli is gone, but playlists can be imported or
> exported from the command line or in the app itself.

NoctaVox will import and export playlists from/to `.m3u` and `.m3u8` filetypes as
well as `.csv` files (for compatibility with third-party Spotify and YouTube
export tools). 

**In the player**, focus on a specific playlist in the **sidebar** and press
`i` to open the import pop-up, or `e` to open the export pop-up.

**From the command line:**

```bash
vox --import-playlist <FILE> [--name <NAME>]     # or -i
vox --export-playlist <PLAYLIST> [FILE]          # or -e
vox --list
```

When exporting without `FILE`, an export is written to `<PLAYLIST>.m3u` in the
current folder. If you create a path and omit the extension, it will fallback
to an `m3u`.

When importing from a `csv`, the file path is matched against your library
first. Failing that, the title must match, along with the artist, or the album
and length. A file that contains no artist will attempt to match on title and
length. CSV files need a header row with some of `Title`, `Artist`, `Album`,
`Duration` and `Path` (the column names used by Exportify will work).

## About

Supported formats: `mp3`, `m4a`, `wav`, `flac`, `alac`, `ogg`, `opus`, `aiff` and `webm`

NoctaVox never modifies your audio files and does not have any online
capabilities. Exporting a playlist creates a file, and asks before replacing
one.

The program relies on accurate tagging, and does not supply a method for
editting tags. It's strongly recommended that users ensure their libraries are
properly tagged. 

> [!TIP]
> NoctaVox supports hot reloading by pressing `Ctrl+u` or `F5` at any
> point during runtime. The reload will reflect updated metadata, new
> additions, and removals, without needing to restart the runtime.

## Voxio Backend 

In order for NoctaVox to recognize the intended vision without compromise, the
Voxio backend was written. While other Rust-powered solutions existed, each one
was missing one or more features that NoctaVox required: Gapless playback, OPUS
support, sample tap for visualizations, and a clean API. Voxio has evolved
since it's inception, and while it is designed specifically to tie into
NoctaVox, the API and structure will integrate nicely into other projects as
well.

If you're looking for an audio engine for your project, consider
[Voxio](https://github.com/Jaxx497/Voxio/).

## FAQ

#### My library appears as a total mess, what's going on?

If your files are not tagged properly, they will not display properly within
NoctaVox. Look into a tagging solution like beets or Mp3Tag.

#### Can I edit tags within NoctaVox?

No. NoctaVox treats your audio files as read-only. Such a functionality may
exist in the future, but only as an *opt-in* function.

#### Does NoctaVox collect user information?

No, NoctaVox does not collect, record, or broadcast user information. The
project contains no online capabilities nor does it modify your audio files.
The only information that noctavox collects is stored within a client-side
database which can be found in the users `$CONFIG/noctavox` directory
(`./config/noctavox` on Linux and `C:/Users/{User}AppData/Roaming/noctavox` on
Windows). This is the basis for most media players.

#### Can I import/export my playlists?

Yes, see [Importing and Exporting Playlists](#importing-and-exporting-playlists).

#### Does Noctavox support scrobbling or Discord Rich Presence?

There is no official functionality for either of these as of now. However, the
database contains a view which would enable anyone to create their own system
which broadcasts the necessary information. Connect to the `noctavox.db`
database in `$CONFIG/noctavox` and use the `SELECT * FROM now_playing_v1` to
access all relevant info. Info is updated on a per second basis. 

> [!IMPORTANT]
> Make sure to enable `broadcast = true` in the config.toml file

#### NoctaVox crashed and now it won't launch. What should I do?

`vox --reset` will destroy the existing database and internal configurations.
If this doesn't fix the issues, file a bug report!

## Other

NoctaVox is a hobby project primary written primarily for educational purposes.
This project seeks to demonstrate an understanding of a variety of programming
fundamentals, including but not limited to multi-threading, atomics, string
interning, database integration, de/serialization, memory management, integrity
hashing, session persistence, OS operations, modular design, view models, state
management, user customization, cross-platform development and much more. 

## Special Thanks
 - [cpal](https://github.com/RustAudio/cpal) - Rust based I/O audio output
   library
 - [ratatui](https://ratatui.rs/) - Rust based TUI library
 - [poketex](https://github.com/ckaznable/poketex) - Helped me understand many
   ratatui principles in practice
 - [termusic](https://github.com/tramhao/termusic) - Excellent codebase from
   which lots of inspiration was drawn
