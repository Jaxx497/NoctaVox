use crate::{database::DbWorker, library::SimpleSong, reset_noctavox, strip_win_prefix, transfer};
use anyhow::{Context, Result, bail};
use clap::{ArgGroup, Parser};
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Parser, Debug)]
#[command(
    name = "NoctaVox",
    version,
    about = "A TUI music player for local files"
)]
#[command(group(
      ArgGroup::new("mode")
          .args(["import_playlist", "export_playlist", "list", "reset"]),
  ))]
struct Cli {
    /// Import a playlist from a csv or m3u file
    #[arg(long, short, value_name = "FILE")]
    import_playlist: Option<String>,

    /// Name for the imported playlist [default: the file name]
    #[arg(long, requires = "import_playlist")]
    name: Option<String>,

    /// Export a playlist, to an .m3u or .csv file
    #[arg(long, short, num_args = 1..=2, value_names = ["PLAYLIST", "FILE"])]
    export_playlist: Option<Vec<String>>,

    /// List playlists in the library
    #[arg(long)]
    list: bool,

    /// Destroy database completely
    #[arg(long)]
    reset: bool,
}

pub fn parse_args() {
    let cli = Cli::parse();

    let result = if let Some(file) = cli.import_playlist {
        import(&file, cli.name)
    } else if let Some(args) = cli.export_playlist {
        export(&args[0], args.get(1).map(String::as_str))
    } else if cli.list {
        list()
    } else if cli.reset {
        reset_noctavox()
    } else {
        Ok(())
    };

    if let Err(e) = result {
        eprintln!("Error: {e:#}");
        std::process::exit(1);
    }
}

/// Capitals don't matter, unless two playlists differ only by them.
fn find<'a>(
    mut names: impl Iterator<Item = &'a (i64, String)> + Clone,
    name: &str,
) -> Option<&'a (i64, String)> {
    let name = name.trim();
    let lower = name.to_lowercase();
    names
        .clone()
        .find(|(_, n)| n == name)
        .or_else(|| names.find(|(_, n)| n.to_lowercase() == lower))
}

fn import(input: &str, name: Option<String>) -> Result<()> {
    let file = transfer::user_path(input)?;
    let default = transfer::playlist_name(&file)?;
    let name = name.map_or(default, |n| n.trim().to_string());
    if name.is_empty() {
        bail!("Give the playlist a name");
    }

    let mut db = DbWorker::new()?;
    if let Some((_, taken)) = find(db.build_playlists()?.keys(), &name) {
        bail!("You already have a playlist named \"{taken}\". Pick another with --name");
    }

    let songs = db.get_all_songs()?;
    if songs.is_empty() {
        bail!("Your library is empty. Run vox and add a music folder first");
    }

    let matched = transfer::match_file(&file, &songs, &db)?;
    let total = matched.total();
    let found = matched.ids.len();
    if found == 0 {
        println!("No songs matched, so no playlist was created");
    } else {
        transfer::create_playlist(&mut db, &name, matched.ids)?;
        println!("Imported {found} of {} to \"{name}\"", song_count(total));
    }

    if !matched.missed.is_empty() {
        println!("Not found in library:");
        for label in &matched.missed {
            println!("  {label}");
        }
    }
    if matched.unreadable > 0 {
        println!("Rows that could not be read: {}", matched.unreadable);
    }

    Ok(())
}

fn song_count(n: usize) -> String {
    match n {
        1 => "1 song".to_string(),
        n => format!("{n} songs"),
    }
}

fn export(playlist: &str, output: Option<&str>) -> Result<()> {
    let mut db = DbWorker::new()?;
    let all = db.build_playlists()?;
    let Some(key) = find(all.keys(), playlist) else {
        bail!("No playlist named \"{playlist}\". See vox --list");
    };

    let file = match output {
        Some(path) => transfer::export_path(transfer::user_path(path)?, &key.1),
        None => PathBuf::from(transfer::default_file_name(&key.1)),
    };
    transfer::check_format(&file)?;
    if file.is_file() && !confirm_overwrite(&file)? {
        println!("Nothing written");
        return Ok(());
    }

    let library = db.get_all_songs()?;
    let songs: Vec<Arc<SimpleSong>> = all[key]
        .iter()
        .filter_map(|(_, id)| library.get(id).cloned())
        .collect();
    transfer::export(&file, &songs, &db.get_song_paths()?)?;

    let shown = std::path::absolute(&file).unwrap_or(file);
    let shown = strip_win_prefix(&shown.to_string_lossy());
    println!("Wrote {} to {shown}", song_count(songs.len()));
    Ok(())
}

fn confirm_overwrite(file: &Path) -> Result<bool> {
    print!("{} already exists. Overwrite? [y/N] ", file.display());
    io::stdout().flush()?;

    let mut answer = String::new();
    io::stdin()
        .read_line(&mut answer)
        .context("Could not read your answer")?;
    Ok(matches!(answer.trim(), "y" | "Y" | "yes"))
}

fn list() -> Result<()> {
    let mut db = DbWorker::new()?;
    let mut all: Vec<_> = db.build_playlists()?.into_iter().collect();
    all.sort_by_key(|((_, name), _)| name.to_lowercase());

    for ((_, name), songs) in all {
        println!("{:>5}  {name}", songs.len());
    }
    Ok(())
}
