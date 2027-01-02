# One artist, two spellings

Status: built on 2027-01-02, then reverted the same day. None of this is in the code now.
It is written down so it can be weighed alongside the other planned database changes.

## The problem

`Her's` and `Her’s` are the same band, but one uses a straight apostrophe and the other a curly one.
The app treats them as two artists.

The cause is in the database, not the sidebar:

1. `artists.name` is `UNIQUE`, but SQLite compares text exactly, so each spelling gets its own row.
2. `albums` is unique on `(title, artist_id)`, so an album can be split the same way.
3. `songs.artist_id` and `songs.album_id` point at whichever row matched the file's tags.
4. On load, each row becomes a name, and the sidebar groups albums by that exact name.

A copy of the real library had:

| Differs by | Artists | Albums |
|---|---|---|
| Apostrophe | 1 pair: `Her's` (11 songs), `Her’s` (9 songs) | none |
| Capitals | 15 pairs, such as `Duv` / `DUV` and `StarBenders` / `Starbenders` | 1 pair: Coldplay's *Viva la Vida*, 1 song and 10 songs |

Only the first row was reported. The second turned up while checking how far the problem went,
and merging those too was my choice, not something that was asked for.

## What I did

The app never uses the database rows directly. `get_all_songs` first loads two lookup tables,
`artist_map` and `album_map` (id to name), and builds every song from them.
I changed how those tables are filled, so that duplicate rows came out as one artist or album.
Nothing was written to the database.

### `src/lib.rs`: `name_key`

Makes a simplified copy of a name for comparing: lowercase, plain quotes and dashes, single spaces.
Both spellings become `her's`. The copy was never shown or stored.

*Why not reuse `fold`, which search uses?* It also drops accents and punctuation, so it would merge
`Yoko` and `Yōko Shimomura`. That suits a search, but not deciding who is the same artist.

### `src/database/queries.rs`: two new queries

`GET_ARTIST_NAMES` and `GET_ALBUM_TITLES` return the same rows as before, sorted by number of songs.

*Why?* One spelling has to win. The first one seen was kept, so the most used had to come first.

### `src/database/mod.rs`

| Change | Why |
|---|---|
| `set_artist_map` gives rows with the same `name_key` the same name | This is the fix for the sidebar. Both `Her's` ids load as one name, so they group together. |
| `set_album_map` picks one id for albums with the same title key and artist | Sharing a name is not enough for albums, because songs are attached to them by id. |
| New field `album_ids` (row id to shared id) | Holds the result of the line above. |
| `get_all_songs` passes each song's `album_id` through `album_ids` | Moves songs from the smaller copy to the bigger one, in memory. The empty copy is then dropped by `build_albums`, which already removes albums without songs. |
| `set_artist_map` runs before `set_album_map` | Albums are now matched by artist, so the artists have to be loaded first. |

### Why there

- Every view gets its songs and albums from these tables, so one fix covered all of them.
- Changing it in the sidebar would have left the headers, search results and album lists split.
- It could be undone by removing the code, which a change to the stored rows could not.

## Effects and gaps

- `DUV` songs showed as `Duv` everywhere, including exported playlists.
- Artist and album totals in the statistics popup still counted both spellings,
  because `GET_STATS` counts rows in the database.
- The duplicate rows stayed, so any new query would have had to deal with them again.
- The scanner was unchanged and still added a row for each new spelling.

## Options

**A. Merge on load** (what I built). Easy to undo and no risk to stored data.
The database stays untidy, and anything that queries it directly still sees duplicates.

**B. Merge in the database.** One row per artist, so statistics and every query are right.
It needs both of these, or the duplicates return:

1. *The scanner matches by key.* `insert_artists`, `insert_albums` and `insert_songs` look names up
   by exact text today. A `name_key` column with the `UNIQUE` constraint on it would enforce this.
2. *A one-time cleanup of existing rows.* Changing the scanner alone fixes nothing that is already
   stored, because unchanged files are not scanned again.

Things to watch in that cleanup:

- **Use `UPDATE` on `songs`, never `INSERT OR REPLACE`.** Replacing a row deletes it first, and plays,
  history, waveforms and playlist entries are set to be deleted along with their song.
- Merge albums before pointing them at the kept artist, or `UNIQUE (title, artist_id)` can fail.
- Back up the database first. The original spelling is then only in the files' tags,
  so undoing a wrong merge means reading those files again.

**C. Fix the tags.** The most correct result, but it is manual and returns with the next odd file.

If the database is being changed anyway, I would choose **B**. It puts the rule in one place and
makes A's extra lookup unnecessary. If it is not, A is the safer choice.

## To decide

- Should names that differ only in capitals be merged, or only quotes, dashes and spacing?
- Which spelling wins: the most used, or the first one added?
- Should exported playlists use the winning spelling or the one in the file's tags?

## The patch

This is the whole change. It applied cleanly to the code it was removed from.

```diff
diff --git a/src/database/mod.rs b/src/database/mod.rs
--- a/src/database/mod.rs
+++ b/src/database/mod.rs
@@ -2,6 +2,7 @@ use crate::{
     DB_PATH, SongMap,
     database::schema::CREATE_SCHEMA,
     library::{LongSong, SimpleSong, SongInfo},
+    name_key,
     ui::LibraryStats,
     user_config,
 };
@@ -32,6 +33,7 @@ pub struct Database {
     conn: Connection,
     artist_map: HashMap<i64, Arc<String>>,
     album_map: HashMap<i64, Arc<String>>,
+    album_ids: HashMap<i64, i64>,
 }
 
 impl Database {
@@ -69,6 +71,7 @@ impl Database {
             conn,
             artist_map: HashMap::new(),
             album_map: HashMap::new(),
+            album_ids: HashMap::new(),
         };
         db.create_tables()?;
         Ok(db)
@@ -136,8 +139,8 @@ impl Database {
     }
 
     pub(crate) fn get_all_songs(&mut self) -> Result<SongMap> {
-        self.set_album_map()?;
         self.set_artist_map()?;
+        self.set_album_map()?;
 
         let mut stmt = self.conn.prepare(GET_ALL_SONGS)?;
 
@@ -156,6 +159,7 @@ impl Database {
                 let duration = AtomicU64::new(duration_f32.as_millis() as u64);
 
                 let album_id = row.get("album_id")?;
+                let album_id = self.album_ids.get(&album_id).copied().unwrap_or(album_id);
                 let album = match self.album_map.get(&album_id) {
                     Some(a) => Arc::clone(a),
                     None => Arc::new("Unknown Album".to_string()),
@@ -310,26 +314,41 @@ impl Database {
         Ok(album_map)
     }
 
+    /// Artists whose names only differ in style share one name.
     fn set_artist_map(&mut self) -> Result<()> {
+        let mut names: HashMap<String, Arc<String>> = HashMap::new();
         self.artist_map = self
             .conn
-            .prepare(GET_ARTIST_MAP)?
+            .prepare(GET_ARTIST_NAMES)?
             .query_map([], |row| {
-                Ok((row.get("id")?, Arc::from(row.get::<_, String>("name")?)))
+                let name: String = row.get("name")?;
+                let shared = names.entry(name_key(&name)).or_insert(Arc::new(name));
+                Ok((row.get("id")?, Arc::clone(shared)))
             })?
             .collect::<Result<HashMap<_, _>, _>>()?;
 
         Ok(())
     }
 
+    /// Needs the artist map. Copies of an album whose names only differ in style share one id.
     fn set_album_map(&mut self) -> Result<()> {
-        self.album_map = self
+        let albums = self
             .conn
-            .prepare(GET_ALBUM_MAP)?
+            .prepare(GET_ALBUM_TITLES)?
             .query_map([], |row| {
-                Ok((row.get("id")?, Arc::from(row.get::<_, String>("title")?)))
+                Ok((row.get("id")?, row.get("title")?, row.get("artist_id")?))
             })?
-            .collect::<Result<HashMap<_, _>, _>>()?;
+            .collect::<Result<Vec<(i64, String, i64)>, _>>()?;
+
+        let mut ids = HashMap::new();
+        self.album_ids.clear();
+        self.album_map.clear();
+        for (id, title, artist_id) in albums {
+            let artist = self.artist_map.get(&artist_id).map(|a| name_key(a));
+            let shared = *ids.entry((artist, name_key(&title))).or_insert(id);
+            self.album_ids.insert(id, shared);
+            self.album_map.insert(id, Arc::new(title));
+        }
 
         Ok(())
     }
diff --git a/src/database/queries.rs b/src/database/queries.rs
--- a/src/database/queries.rs
+++ b/src/database/queries.rs
@@ -77,6 +77,23 @@ pub const GET_ALBUM_MAP: &str = "
     SELECT id, title, artist_id FROM albums
 ";
 
+// The most used spelling of a name comes first.
+pub const GET_ARTIST_NAMES: &str = "
+    SELECT a.id, a.name
+    FROM artists a
+    LEFT JOIN songs s ON s.artist_id = a.id
+    GROUP BY a.id
+    ORDER BY COUNT(s.id) DESC, a.id
+";
+
+pub const GET_ALBUM_TITLES: &str = "
+    SELECT b.id, b.title, b.artist_id
+    FROM albums b
+    LEFT JOIN songs s ON s.album_id = b.id
+    GROUP BY b.id
+    ORDER BY COUNT(s.id) DESC, b.id
+";
+
 pub const ALBUM_BUILDER: &str = "
     SELECT 
         id, artist_id 
diff --git a/src/lib.rs b/src/lib.rs
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -204,6 +204,21 @@ pub(crate) fn fold(s: &str) -> (String, Vec<u32>) {
     (folded, origins)
 }
 
+/// The same for names that only differ in capitals, spacing, or the style of quotes and dashes.
+pub(crate) fn name_key(s: &str) -> String {
+    let plain: String = s
+        .chars()
+        .map(|c| match c {
+            '‘' | '’' | 'ʼ' | '`' | '´' => '\'',
+            '“' | '”' => '"',
+            '‐' | '‑' | '–' | '—' | '−' => '-',
+            _ => c,
+        })
+        .collect();
+    let words: Vec<_> = plain.split_whitespace().collect();
+    words.join(" ").to_lowercase()
+}
+
 pub fn normalize_metadata_str(s: &str) -> String {
     s.nfc()
         .filter(|c| match c {
```
