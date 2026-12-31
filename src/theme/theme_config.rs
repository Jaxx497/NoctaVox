use crate::{
    theme::{
        ParsedBar, ParsedOscillo, ParsedSpectrum, ParsedWaveform, ProgressGradient, ThemeImport,
        theme_utils::parse_display,
    },
    user_config,
};
use anyhow::{Result, anyhow};
use ratatui::{
    style::Color,
    symbols::Marker,
    widgets::BorderType,
};
use std::{path::Path, rc::Rc, sync::Arc};

#[derive(Clone)]
pub struct ThemeConfig {
    pub name: String,
    pub is_dark: bool,

    // Surface Colors
    pub surface_global: Color,   // Global bg
    pub surface_active: Color,   // Focused pane
    pub surface_inactive: Color, // Inactive pane
    pub surface_error: Color,    // Error popup bg

    // Text colors
    pub text_primary: Color,      // Focused text
    pub text_secondary: Color,    // Accented text
    pub text_secondary_in: Color, // Accented text
    pub text_muted: Color,        // Inactive/quiet text
    pub text_selection: Color,    // Text inside of selection bar

    // Border colors
    pub border_active: Color,   // Border highlight
    pub border_inactive: Color, // Border Inactive

    // Selection colors
    pub accent: Color,          // Selection Bar color
    pub accent_inactive: Color, // Selection inactive

    // Border configuration
    pub border_type: BorderType,

    // Progress Displays
    pub bar: ParsedBar,
    pub waveform: ParsedWaveform,
    pub spectrum: ParsedSpectrum,
    pub oscillo: ParsedOscillo,

    pub progress_style: Marker,

    pub icons: ThemeIcons,
}

#[derive(Clone)]
pub struct ThemeIcons {
    pub decorator: Rc<str>,
    pub playing: Rc<str>,
    pub paused: Rc<str>,
    pub queued: Rc<str>,
    pub repeat: Rc<str>,
    pub upcoming: Rc<str>,
    pub selected: Rc<str>,
    pub expanded: Rc<str>,
    pub collapsed: Rc<str>,
    pub sort: Rc<str>,
    pub albums: Rc<str>,
    pub playlists: Rc<str>,
    pub missing: Rc<str>,
}

impl ThemeConfig {
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let file_str = std::fs::read_to_string(path.as_ref())?;
        let config = toml::from_str::<ThemeImport>(&file_str)?;
        let mut theme = Self::try_from(&config)?;

        theme.name = match config.meta.name.as_deref().map(str::trim) {
            Some(name) if !name.is_empty() => name.to_string(),
            _ => path
                .as_ref()
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or(anyhow!("Could not identify theme name"))?
                .to_string(),
        };

        Ok(theme)
    }
}

impl TryFrom<&ThemeImport> for ThemeConfig {
    type Error = anyhow::Error;

    fn try_from(config: &ThemeImport) -> anyhow::Result<Self> {
        let colors = &config.colors;
        let progress = config.progress.as_ref();

        let accent = *colors.accent;
        let pcolor = progress
            .and_then(|p| p.color.as_ref())
            .map(ProgressGradient::from_raw)
            .transpose()?
            .unwrap_or(ProgressGradient::Static(accent));

        let speed = progress.and_then(|p| p.speed);

        let fallback_icons = &user_config().icons;
        let config_icons = config.icons.as_ref();

        Ok(ThemeConfig {
            name: String::new(),

            surface_global: *colors.surface_global,
            surface_active: *colors.surface_active,
            surface_inactive: *colors.surface_inactive,
            surface_error: *colors.surface_error,

            text_primary: *colors.text_primary,
            text_secondary: *colors.text_secondary,
            text_secondary_in: *colors.text_secondary_in,
            text_selection: *colors.text_selection,
            text_muted: *colors.text_muted,

            border_active: *colors.border_active,
            border_inactive: *colors.border_inactive,

            accent,
            accent_inactive: *colors.accent_inactive,

            border_type: config
                .borders
                .as_ref()
                .and_then(|b| b.style)
                .unwrap_or(BorderType::Rounded),

            progress_style: parse_display(progress.and_then(|p| p.style.as_deref())),

            bar: ParsedBar::parse(progress.and_then(|p| p.bar.as_ref()), &pcolor, speed)?,

            oscillo: ParsedOscillo::parse(
                progress.and_then(|p| p.oscilloscope.as_ref()),
                &pcolor,
                speed,
            )?,

            spectrum: ParsedSpectrum::parse(
                progress.and_then(|p| p.spectrum.as_ref()),
                &pcolor,
                speed,
            )?,

            waveform: ParsedWaveform::parse(
                progress.and_then(|p| p.waveform.as_ref()),
                &pcolor,
                speed,
            )?,

            icons: ThemeIcons {
                decorator: Rc::from(
                    config_icons
                        .and_then(|e| e.decorator.as_deref())
                        .unwrap_or(&fallback_icons.decorator),
                ),

                playing: Rc::from(
                    config_icons
                        .and_then(|e| e.playing.as_deref())
                        .unwrap_or(&fallback_icons.playing),
                ),

                paused: Rc::from(
                    config_icons
                        .and_then(|e| e.paused.as_deref())
                        .unwrap_or(&fallback_icons.paused),
                ),

                queued: Rc::from(
                    config_icons
                        .and_then(|e| e.queued.as_deref())
                        .unwrap_or(&fallback_icons.queued),
                ),

                repeat: Rc::from(
                    config_icons
                        .and_then(|e| e.repeat.as_deref())
                        .unwrap_or(&fallback_icons.repeat),
                ),

                upcoming: Rc::from(
                    config_icons
                        .and_then(|e| e.upcoming.as_deref())
                        .unwrap_or(&fallback_icons.upcoming),
                ),

                selected: Rc::from(
                    config_icons
                        .and_then(|e| e.selected.as_deref())
                        .unwrap_or(&fallback_icons.selected),
                ),

                expanded: Rc::from(
                    config_icons
                        .and_then(|e| e.expanded.as_deref())
                        .unwrap_or(&fallback_icons.expanded),
                ),

                collapsed: Rc::from(
                    config_icons
                        .and_then(|e| e.collapsed.as_deref())
                        .unwrap_or(&fallback_icons.collapsed),
                ),

                sort: Rc::from(
                    config_icons
                        .and_then(|e| e.sort.as_deref())
                        .unwrap_or(&fallback_icons.sort),
                ),

                albums: Rc::from(
                    config_icons
                        .and_then(|e| e.albums.as_deref())
                        .unwrap_or(&fallback_icons.albums),
                ),

                playlists: Rc::from(
                    config_icons
                        .and_then(|e| e.playlists.as_deref())
                        .unwrap_or(&fallback_icons.playlists),
                ),

                missing: Rc::from(
                    config_icons
                        .and_then(|e| e.missing.as_deref())
                        .unwrap_or(&fallback_icons.missing),
                ),
            },

            is_dark: config.meta.dark.unwrap_or(true),
        })
    }
}

impl Default for ThemeConfig {
    fn default() -> Self {
        use super::*;
        let icons = &user_config().icons;

        ThemeConfig {
            name: String::from("Noctavox_Alpha"),
            is_dark: true,

            surface_global: DARK_GRAY_FADED,
            surface_active: DARK_GRAY,
            surface_inactive: DARK_GRAY_FADED,
            surface_error: GOOD_RED_DARK,

            text_primary: DARK_WHITE,
            text_muted: MID_GRAY,
            text_selection: DARK_GRAY,
            text_secondary: GOOD_RED,
            text_secondary_in: GOOD_RED_DARK,

            border_active: GOLD,
            border_inactive: DARK_GRAY_FADED,

            accent: GOLD,
            accent_inactive: GOLD_FADED,

            border_type: BorderType::Rounded,

            progress_style: Marker::Braille,

            bar: ParsedBar::parse(None, &ProgressGradient::Static(GOLD), None)
                .expect("If you see this, what have you done?"),

            oscillo: ParsedOscillo {
                color: ProgressGradient::Gradient(Arc::from([
                    DARK_WHITE,
                    GOOD_RED_DARK,
                    DARK_GRAY,
                ])),
                speed: NONWAVEFORM_SPEED,
            },

            spectrum: ParsedSpectrum {
                colors: ProgressGradient::Gradient(Arc::from([
                    DARK_WHITE,
                    GOOD_RED_DARK,
                    DARK_GRAY,
                ])),
                mirror: SPECTRUM_MIRROR,
                decay: SPECTRUM_DECAY,
                speed: NONWAVEFORM_SPEED,
            },

            waveform: ParsedWaveform {
                active_color: ProgressGradient::Gradient(Arc::from([
                    DARK_WHITE,
                    GOOD_RED_DARK,
                    DARK_GRAY,
                ])),
                inactive_color: InactiveGradient::Dimmed,
                speed: WAVEFORM_SPEED / 10.0,
            },

            icons: ThemeIcons {
                decorator: Rc::from(icons.decorator.as_str()),
                playing: Rc::from(icons.playing.as_str()),
                paused: Rc::from(icons.paused.as_str()),
                queued: Rc::from(icons.queued.as_str()),
                repeat: Rc::from(icons.repeat.as_str()),
                upcoming: Rc::from(icons.upcoming.as_str()),
                selected: Rc::from(icons.selected.as_str()),
                expanded: Rc::from(icons.expanded.as_str()),
                collapsed: Rc::from(icons.collapsed.as_str()),
                sort: Rc::from(icons.sort.as_str()),
                albums: Rc::from(icons.albums.as_str()),
                playlists: Rc::from(icons.playlists.as_str()),
                missing: Rc::from(icons.missing.as_str()),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{USER_CONFIG, config::UserIcons};

    #[test]
    fn icons_come_from_theme_then_config_then_default() {
        let config = "[icons]\nsort = \"config\"\nupcoming = \"config\"";
        let _ = USER_CONFIG.set(toml::from_str(config).unwrap());

        let theme = include_str!("../../docs/theme_examples/Vesper.toml");
        let theme = format!("{theme}\n[icons]\nsort = \"theme\"");
        let theme = toml::from_str::<ThemeImport>(&theme).unwrap();
        let icons = ThemeConfig::try_from(&theme).unwrap().icons;
        assert_eq!(&*icons.sort, "theme");
        assert_eq!(&*icons.upcoming, "config");
        assert_eq!(&*icons.albums, UserIcons::ALBUMS);

        // With no theme files at all, the config still counts.
        assert_eq!(&*ThemeConfig::default().icons.sort, "config");
    }
}
