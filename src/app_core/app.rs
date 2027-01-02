use crate::{
    Library, TAP_CAPACITY, USER_CONFIG, UserConfig,
    app_core::{NoctaVox, key_loop, tick_loop},
    config::{TIMING, Timing},
    overwrite_line,
    playback::ValidatedSong,
    player::PlayerHandle,
    tui,
    ui::{Mode, PopupType, SettingsMode, UiState},
    user_config,
};
use anyhow::Result;
use ratatui::crossterm::{
    execute,
    terminal::{BeginSynchronizedUpdate, EndSynchronizedUpdate},
};
use std::{io::stdout, rc::Rc};
use voxio::{Vox, VoxConfig};

impl NoctaVox {
    pub fn new() -> Result<Self> {
        let config_err = Self::load_config();
        Self::init_timings();

        let lib = Rc::new(Library::init_and_build()?);

        let (mut vox, events) = Vox::new_with_config(VoxConfig {
            tap_capacity: TAP_CAPACITY,
            ..Default::default()
        })?;
        let tap = vox.take_tap().expect("Vox yields its tap on first call");
        vox.set_replaygain(user_config().general.replay_gain);
        let vox = Rc::new(vox);

        let player = PlayerHandle::new(Rc::clone(&vox), events)?;

        let media_controls = crate::media_controls::MediaControlsHandle::new()
            .map_err(|e| eprintln!("OS media controls unavailable: {e}"))
            .ok();

        let mut nv = NoctaVox {
            player,
            ui: UiState::new(lib, vox, tap),
            library_refresh_rec: None,
            media_controls,
            tick_sync: 0,
            restored_song_id: None,
            rescan: false,
        };

        if let Some(e) = config_err {
            nv.ui.set_error(e);
        }

        Ok(nv)
    }

    pub fn run(&mut self) {
        match ratatui::run(|t| -> anyhow::Result<()> {
            self.preload_lib();
            self.restore_last_session();
            let _ = self.restore_last_played();

            if self.ui.library().roots.is_empty() && !self.ui.popup.is_open() {
                self.ui
                    .show_popup(PopupType::Settings(SettingsMode::AddRoot));
            }

            let key_rx = key_loop();
            let tick_rx = tick_loop();

            loop {
                self.select_shortcut(&key_rx, &tick_rx);

                execute!(stdout(), BeginSynchronizedUpdate)?;
                t.draw(|f| tui::render(f, &mut self.ui))?;
                execute!(stdout(), EndSynchronizedUpdate)?;

                if self.ui.get_mode() == Mode::QUIT {
                    self.ui.update_now_playing_elapsed();
                    self.player.stop();
                    if let Some(mc) = self.media_controls.take() {
                        std::thread::spawn(move || drop(mc));
                    }
                    break;
                }
            }
            Ok(())
        }) {
            Ok(_) => {
                let _ = overwrite_line("Shutting down... do not close terminal!");
                let _ = overwrite_line("Thank you for using NoctaVox!\n\n");
            }
            Err(e) => eprintln!("TERMINATED WITH ERROR: {e}"),
        };
    }

    fn load_config() -> Option<anyhow::Error> {
        match UserConfig::load() {
            Ok(cfg) => {
                let _ = USER_CONFIG.set(cfg);
                None
            }
            Err(e) => {
                let _ = USER_CONFIG.set(UserConfig::default());
                Some(e)
            }
        }
    }

    fn init_timings() {
        let fps = USER_CONFIG
            .get()
            .expect("Failed to read user config")
            .general
            .framerate;
        let _ = TIMING.set(Timing::from_fps(fps));
    }

    fn preload_lib(&mut self) {
        let lib = Rc::clone(self.ui.library());
        if let Err(e) = self.ui.sync_library(Rc::clone(&lib)) {
            self.ui.set_error(e);
        }
        let _ = self.ui.playback.load_history(lib.get_songs_map());
    }

    fn restore_last_session(&mut self) {
        let _ = self.ui.restore_last_state();
    }

    fn restore_last_played(&mut self) -> Result<()> {
        if let Ok((song_id, elapsed_secs)) = self.ui.restore_last_played()
            && let Some(song) = self.ui.library().get_song_by_id(song_id)
        {
            let song = ValidatedSong::new(song)?;

            self.restored_song_id = Some(song_id);
            self.play_song(song.as_ref())?;

            self.player.seek_to(elapsed_secs);

            if !user_config().general.auto_resume {
                self.player.pause();
            }
        }
        Ok(())
    }
}
