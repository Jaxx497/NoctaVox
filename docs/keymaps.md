# Keymaps and Controls

Because Noctavox is a modal program, keymaps depend on the specific context in
which they are used. Contexts are defined by a combination of the mode (e.g.
Library, Queue, Search) and the Pane (e.g. Main pane, sidebar, popup, etc.).
Global keymaps and playback keymaps will work in almost every context, with the
exception of searching as not to affect a user's search query. 

**Keymaps are case sensitive.**

> **Tip:** Press `?` at any time to open the in-app keymap guide.

## Global Keymaps

#### Navigation
| Action      | Keymap |
| ----------- | ----------- |
| Select / Confirm* | `Enter`|
| Scroll Up* | `k` `↑` |
| Scroll Down* | `j` `↓` |
| Scroll Down (5 / 50 Items) | `d` `D`|
| Scroll Up (5 / 50 Items) | `u` `U`|
| Go to Top / Bottom | `g` `G` |
| Go to album of now playing| `=` |

#### Views
| Action      | Keymap |
| ----------- | ----------- |
| Jump to Playlists | `Ctrl` + `t`|
| Queue View | `Ctrl` + `q`|
| Change Sidebar Size | `[` `]` |
| Smooth Waveform | `{` `}` |
| Minimal Mode | `m` |
| Compact Song List (outside Minimal Mode) | `M` |
| Toggle Borders | `b` |
| Fullscreen Progress View | `f` |
| Cycle display widget | `w` |
| ProgressBar View | `B` |
| Oscilloscope View | `O` |
| Spectrum-Analyzer View | `S` |
| Waveform View | `W` |
| Toggle Repeat Song | `Ctrl` + `r` |

#### General
| Action      | Keymap |
| ----------- | ----------- |
| Search | `/` |
| Keymap Guide | `?` |
| Statistics | `\` |
| Volume Up / Down | `+` `-` |
| Open Settings | ``` ` ``` \| `~` |
| Clear Popup / Exit Search | `Esc` |
| Update Library | `F5` \| `Ctrl` + `u` |
| Hot Reload Current Theme | `F6` |
| Open Theme Manager | `C`|
| Cycle Theme | `<` `>` \| `,` `.` |
| Quit | `Ctrl` + `c`|

 > **Note:** Library updates run in the background — a progress bar appears in
 > the buffer line while the refresh is underway.

## Playback Keymaps
These keymaps will work in most contexts.

| Action      | Keymap |
| ----------- | ----------- |
| Toggle Pause | `Space` |
| Seek Forward (5s / 30s)| `n` `N` |
| Seek Back (5s / 30s)| `p` `P` |
| Play Next in Queue | `Ctrl` + `n`|
| Play Prev in History | `Ctrl` + `p`|
| Stop & Clear Queue | `Ctrl` + `s`|

> **Tip:** `Ctrl` + `n` and `Ctrl` + `p` work everywhere — even while searching
> or inside a popup. Seek step sizes are configurable via `seek_small` and
> `seek_large` in the config.

## Main Pane Keymaps
The main pane is defined as the larger pane on the right where individual songs
are displayed. 

| Action      | Keymap |
| ----------- | ----------- |
| Play Song | `Enter` |
| Queue Song | `q` |
| Add to Playlist | `a` |
| Go to Album | `Ctrl` + `a` |
| Queue All Songs | `Q` |
| Queue Selection Shuffled | `s` |
| Go back to Sidebar | `h` `←`|
> **Add to Playlist Shortcut:** Press `aa` on a song (or selection) to add it to the
> most recently modified playlist, bypassing the popup. 

#### Multi-Selection

| Action      | Keymap |
| ----------- | ----------- |
| Toggle Multi-Selection* | `v` |
| Toggle Multi-Selection on all Relevant Items | `V` |
| Clear Multi-Selection | `Ctrl` + `v` |

> **Multi-selection** enables users to select multiple songs to add, queue, or
> remove from a playlist or the queue. Selection order is preserved.

#### Playlist/Queue Specific

| Action      | Keymap |
| ----------- | ----------- |
| Remove Song | `x` |
| Shift Song/Selection Down | `J` |
| Shift Song/Selection Position Up | `K` |
| Shuffle Queue (Queue Mode Only) | `s` |


## Sidebar Keymaps
These keymaps apply when the sidebar is focused.

The sidebar is a single tree containing both albums and playlists, grouped
under the `ALBUMS` and `PLAYLISTS` headers. When sorting by artist, albums nest
one level deeper under an artist header. Rows are either **headers** (which
fold) or **leaves** (an album or a playlist).

| Action      | Keymap |
| ----------- | ----------- |
| Toggle header <br> Open leaf in main pane | `Enter` |
| Expand header <br> Open leaf in main pane | `l` `→` `Tab` |
| Collapse header, or jump to parent | `h` `←` |
| Expand everything | `L` |
| Queue Full Entity | `q` |
| Queue and Shuffle Entity | `s` |
| Toggle Album Sorting Key<br> `Artist` `Album Title` `Year` | `Ctrl` + `h` <br> `Ctrl` + `l` |

> **Note:** `h` collapses the current header if it's open; otherwise it
> collapses the parent and moves the cursor there. This makes repeated `h`
> presses walk back up the tree.

#### Playlist Rows

These apply when a playlist row is selected. `c` works from anywhere in the
sidebar, and `i` from anywhere under Playlists.

| Action      | Keymap |
| ----------- | ----------- |
| Create New Playlist | `c` |
| Rename Playlist | `r` |
| Delete Playlist | `x` |
| Import Playlist | `i` |
| Export Playlist | `e` |

> **Note:** Add an entire album or playlist to the queue by pressing `q`
> directly from the sidebar pane. If nothing is playing, then the first element
> of the selected entity will begin playing automatically.

## Numeric Command Prefix
A number of commands can be prefixed with a numeric value to enhance user
control and precision. To use, simply type a value before certain commands. The
numeric buffer holds the 3 last digits passed to it. The buffer will clear
after any given command, but can also be manually cleared with either `Esc` or
`Backspace`. Playing a track number that doesn't exist will result in an error,
while `g` will go to the last song.

Currently, the scroll, multi-select, and play functions support these prefixes.

`11j` will scroll down 11 indices. \
`23g` will move the cursor to the 23rd index on any tracklist. \
`8v` will select the current and the next 8 items. (If all items are selected,
they will be deselected instead). \
`12<Enter>` will select and play the 12th track on a given tracklist (album,
playlist, queue, or search results).
