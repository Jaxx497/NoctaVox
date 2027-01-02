use crate::{
    app_core::NoctaVox,
    config::timing,
    key_handler::Action,
    ui::{Flash, Mode},
};
use anyhow::Result;
use crossbeam_channel::{Receiver, TrySendError};
use ratatui::crossterm::{self, event::KeyEvent};

impl NoctaVox {
    #[rustfmt::skip]
    pub fn handle_action(&mut self, action: Action) -> Result<()> {
        match action {
            // Player 
            Action::Play(c)         => self.play_selected_song(c)?,
            Action::TogglePlayback  => self.player.toggle_playback(),
            Action::Stop            => self.stop(),
            Action::Seek(s)         => self.player.seek(s),
            Action::PlayNext        => self.play_next()?,
            Action::PlayPrev        => self.play_prev()?,
            Action::VolumeShift(v)  => {
                self.player.adjust_volume(v);
                self.ui.set_flash(Flash::Volume);
            }

            // UI 
            Action::Scroll(s)       => self.ui.scroll(s),
            Action::GoToTrack(c)    => self.ui.jump_to_track(c),
            Action::GoToAlbum       => self.ui.go_to_album()?,
            Action::GoTo(r)         => self.ui.go_to(r),
            Action::GoToNowPlaying  => self.ui.go_to_now_playing()?,
            Action::ChangeMode(m)   => self.ui.set_mode(m),
            Action::ChangePane(p)   => self.ui.set_pane(p),
            Action::SortColumnsNext => self.ui.next_song_column(),
            Action::SortColumnsPrev => self.ui.prev_song_column(),
            Action::ToggleAlbumSort(next)   => self.ui.toggle_album_sort(next),


            Action::SidebarToggle   => self.ui.sidebar_toggle(),
            Action::SidebarCollapse => self.ui.sidebar_collapse(),
            Action::SidebarExpand   => self.ui.sidebar_expand(),
            Action::SidebarExpandAll=> self.ui.sidebar_expand_all(),

            // Search Related
            Action::UpdateSearch(k) => self.ui.process_search(k),
            Action::SendSearch      => self.ui.send_search(),

            //Playlist
            Action::CreatePlaylist  => self.ui.create_playlist_popup(),
            Action::CreatePlaylistConfirm => self.ui.create_playlist()?,

            Action::CreatePlaylistWithSongs => self.ui.create_playlist_with_songs_popup(),
            Action::CreatePlaylistWithSongsConfirm => self.ui.create_playlist_with_songs()?,

            Action::RenamePlaylist  => self.ui.rename_playlist_popup(),
            Action::RenamePlaylistConfirm => self.ui.rename_playlist()?,

            Action::DeletePlaylist  => self.ui.delete_playlist_popup(),
            Action::DeletePlaylistConfirm => self.ui.delete_playlist()?,

            Action::ImportPlaylist  => self.ui.import_playlist_popup(),
            Action::ImportPlaylistConfirm => self.ui.import_playlist()?,

            Action::ExportPlaylist  => self.ui.export_playlist_popup(),
            Action::ExportPlaylistConfirm => self.ui.export_playlist()?,

            // Queue
            Action::QueueSong       => self.queue_handler(None)?,
            Action::QueueMany{sel_type, shuffle} => self.queue_selection(sel_type, shuffle)?,
            Action::RemoveSong      => self.remove_song()?,
            Action::AddToPlaylist   => self.ui.add_to_playlist_popup(),
            Action::AddToPlaylistConfirm => self.ui.add_to_playlist()?,

            Action::ToggleRepeat => self.toggle_repeat(),

            Action::ShuffleElements => self.shuffle_queue(),

            Action::MultiSelect(x)   => self.ui.toggle_multi_selection(x)?,
            Action::MultiSelectAll   => self.ui.multi_select_all()?,
            Action::ClearMultiSelect => self.ui.clear_multi_select(),
            Action::ClearKeyBuffer   => self.ui.key_buffer.clear(),

            Action::ShiftPosition(direction) => self.shift_position(direction)?,
            Action::IncrementWFSmoothness(direction) => self.ui.viz.increment_wf_smoothness(direction),
            Action::IncrementSidebarSize(x) => self.ui.adjust_sidebar_size(x),

            Action::NextProgressDisplay     => self.ui.viz.next_progress_display(),
            Action::SetProgressDisplay(p)   => self.ui.viz.set_progress_display(p),
            Action::RevertFullscreen        => self.ui.revert_fullscreen(),

            Action::SwapLayout      => self.ui.swap_layout(),
            Action::ToggleCompact   => self.ui.toggle_compact(),

            Action::ThemeRefresh    => self.ui.refresh_current_theme(),
            Action::ThemeManager    => self.ui.open_theme_manager(),
            Action::CycleTheme(dir) => self.ui.cycle_theme(dir),
            Action::ToggleBorders   => self.ui.toggle_borders(),

            // Ops

            Action::ShowStats       => self.ui.show_stats_popup()?,
            Action::ShowKeymaps     => self.ui.show_keymap_guide(),
            Action::PopupInput(key) => self.ui.process_popup_input(&key),
            Action::PopupNextField  => self.ui.next_popup_field(),
            Action::ClosePopup      => self.ui.close_popup(),
            Action::SoftReset       => self.ui.soft_reset(),
            Action::UpdateLibrary   => self.update_library()?,
            Action::QUIT            => self.ui.set_mode(Mode::QUIT),

            Action::ViewSettings    => self.activate_settings(),
            Action::PopupScroll(i)  => self.ui.popup_scroll(i),
            Action::RootAdd         => self.settings_add_root(),
            Action::RootRemove      => self.settings_remove_root(),
            Action::RootConfirm     => self.settings_root_confirm()?,

            _ => (),
        }
        self.ui.key_buffer.clear();
        Ok(())
    }
}

pub fn tick_loop() -> Receiver<()> {
    let (tick_tx, tick_rx) = crossbeam_channel::bounded(1);

    std::thread::spawn(move || {
        loop {
            std::thread::sleep(timing().refresh_rate);
            if let Err(TrySendError::Disconnected(_)) = tick_tx.try_send(()) {
                break;
            }
        }
    });

    tick_rx
}

pub fn key_loop() -> Receiver<KeyEvent> {
    let (key_tx, key_rx) = crossbeam_channel::unbounded();

    // 2. SPAWN the input thread (offloading)
    std::thread::spawn(move || {
        loop {
            if let Ok(crossterm::event::Event::Key(key)) = crossterm::event::read()
                && key.kind == crossterm::event::KeyEventKind::Press
            {
                let _ = key_tx.send(key);
            }
        }
    });

    key_rx
}
