//! The settings, remembered in the platform's configuration directory: the
//! paint selection, the music and sound effects switches and the haptics switch.
//!
//! Each is a small file named like the browser version's `localStorage` key,
//! with the same content: `paint.json` holds the same JSON
//! (`{"id":"…","customColor":"#rrggbb"}`), `music`, `effects` and `haptics`
//! hold `on` or `off`. Whatever is missing or invalid keeps its default.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use game_core::PaintSelection;

/// The directory's name, below the platform's configuration directory.
pub const APP_DIRECTORY: &str = "anubis-must-paint-the-wall";
const PAINT_FILE: &str = "paint.json";
const MUSIC_FILE: &str = "music";
const EFFECTS_FILE: &str = "effects";
const HAPTICS_FILE: &str = "haptics";
const ON: &str = "on";
const OFF: &str = "off";

/// The platform's configuration directory for the game, from the environment (`env` looks up
/// a variable): `$XDG_CONFIG_HOME` or `~/.config` on Linux and other Unix systems,
/// `~/Library/Application Support` on macOS, `%APPDATA%` on Windows.
pub fn config_directory(os: &str, env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let non_empty = |name: &str| env(name).filter(|value| !value.is_empty());
    let base = match os {
        "windows" => PathBuf::from(non_empty("APPDATA")?),
        "macos" => Path::new(&non_empty("HOME")?).join("Library/Application Support"),
        _ => non_empty("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| Some(Path::new(&non_empty("HOME")?).join(".config")))?,
    };
    Some(base.join(APP_DIRECTORY))
}

/// Everything the game remembers.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub paint: PaintSelection,
    pub music: bool,
    pub effects: bool,
    /// Gamepad rumble.
    pub haptics: bool,
}

impl Default for Settings {
    /// The default paint, and everything on.
    fn default() -> Self {
        Self {
            paint: PaintSelection::default(),
            music: true,
            effects: true,
            haptics: true,
        }
    }
}

/// Where the settings are kept: a directory, or nowhere (they are then just not remembered).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsStore {
    directory: Option<PathBuf>,
}

impl SettingsStore {
    /// The store in `directory`, which is created on the first save.
    pub fn in_directory(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: Some(directory.into()),
        }
    }

    /// The store in the platform's configuration directory, if there is one.
    pub fn for_platform() -> Self {
        Self {
            directory: config_directory(std::env::consts::OS, |name| std::env::var(name).ok()),
        }
    }

    /// A store that remembers nothing.
    pub fn nowhere() -> Self {
        Self { directory: None }
    }

    pub fn directory(&self) -> Option<&Path> {
        self.directory.as_deref()
    }

    /// The saved settings; anything missing or invalid keeps its default.
    pub fn load(&self) -> Settings {
        let read = |file: &str| {
            let directory = self.directory.as_ref()?;
            fs::read_to_string(directory.join(file)).ok()
        };
        let switch = |file: &str| read(file).is_none_or(|saved| saved.trim() != OFF);
        Settings {
            paint: read(PAINT_FILE).map_or_else(PaintSelection::default, |saved| {
                PaintSelection::from_json(&saved)
            }),
            music: switch(MUSIC_FILE),
            effects: switch(EFFECTS_FILE),
            haptics: switch(HAPTICS_FILE),
        }
    }

    /// Saves the paint selection.
    pub fn save_paint(&self, paint: &PaintSelection) -> io::Result<()> {
        self.write(PAINT_FILE, &paint.to_json())
    }

    /// Saves the three switches.
    pub fn save_switches(&self, settings: &Settings) -> io::Result<()> {
        let value = |on: bool| if on { ON } else { OFF };
        self.write(MUSIC_FILE, value(settings.music))?;
        self.write(EFFECTS_FILE, value(settings.effects))?;
        self.write(HAPTICS_FILE, value(settings.haptics))
    }

    /// Saves everything.
    pub fn save(&self, settings: &Settings) -> io::Result<()> {
        self.save_paint(&settings.paint)?;
        self.save_switches(settings)
    }

    fn write(&self, file: &str, content: &str) -> io::Result<()> {
        let Some(directory) = &self.directory else {
            return Ok(());
        };
        fs::create_dir_all(directory)?;
        fs::write(directory.join(file), content)
    }
}

#[cfg(test)]
mod tests {
    use game_core::{PaintId, Rgb};

    use super::*;

    /// A new, empty directory for one test.
    fn temporary_directory(name: &str) -> PathBuf {
        let directory = std::env::temp_dir()
            .join(format!("game-desktop-test-{}", std::process::id()))
            .join(name);
        let _ = fs::remove_dir_all(&directory);
        directory
    }

    fn environment<'a>(variables: &'a [(&str, &str)]) -> impl Fn(&str) -> Option<String> + 'a {
        |name| {
            variables
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        }
    }

    #[test]
    fn config_directories_per_platform() {
        let variables = [
            ("HOME", "/home/anubis"),
            ("APPDATA", r"C:\Users\Anubis\AppData\Roaming"),
        ];
        assert_eq!(
            config_directory("linux", environment(&variables)),
            Some(PathBuf::from(
                "/home/anubis/.config/anubis-must-paint-the-wall"
            ))
        );
        assert_eq!(
            config_directory("macos", environment(&variables)),
            Some(PathBuf::from(
                "/home/anubis/Library/Application Support/anubis-must-paint-the-wall"
            ))
        );
        assert_eq!(
            config_directory("windows", environment(&variables)),
            Some(PathBuf::from(r"C:\Users\Anubis\AppData\Roaming").join(APP_DIRECTORY))
        );
    }

    #[test]
    fn xdg_config_home_wins_if_absolute() {
        let variables = [("HOME", "/home/anubis"), ("XDG_CONFIG_HOME", "/config")];
        assert_eq!(
            config_directory("linux", environment(&variables)),
            Some(PathBuf::from("/config/anubis-must-paint-the-wall"))
        );
        let relative = [("HOME", "/home/anubis"), ("XDG_CONFIG_HOME", "config")];
        assert_eq!(
            config_directory("freebsd", environment(&relative)),
            Some(PathBuf::from(
                "/home/anubis/.config/anubis-must-paint-the-wall"
            ))
        );
        assert_eq!(config_directory("linux", environment(&[])), None);
        assert_eq!(
            config_directory("windows", environment(&[("APPDATA", "")])),
            None
        );
    }

    #[test]
    fn nothing_saved_is_the_default() {
        let store = SettingsStore::in_directory(temporary_directory("empty"));
        assert_eq!(store.load(), Settings::default());
        assert_eq!(SettingsStore::nowhere().load(), Settings::default());
        assert!(SettingsStore::nowhere().save(&Settings::default()).is_ok());
    }

    #[test]
    fn round_trip() {
        let directory = temporary_directory("round-trip");
        let store = SettingsStore::in_directory(&directory);
        let mut settings = Settings {
            music: false,
            effects: true,
            haptics: false,
            ..Settings::default()
        };
        settings.paint.set_custom_colour(Rgb::hex("#123456"));
        store.save(&settings).expect("saved");
        assert_eq!(store.load(), settings);
        assert_eq!(store.directory(), Some(directory.as_path()));
        let json = fs::read_to_string(directory.join(PAINT_FILE)).expect("paint saved");
        assert_eq!(json, r##"{"id":"custom","customColor":"#123456"}"##);
        assert_eq!(
            fs::read_to_string(directory.join(MUSIC_FILE)).ok(),
            Some(OFF.into())
        );
    }

    #[test]
    fn invalid_files_keep_the_defaults() {
        let directory = temporary_directory("invalid");
        fs::create_dir_all(&directory).expect("created");
        fs::write(directory.join(PAINT_FILE), "{not json").expect("written");
        fs::write(directory.join(EFFECTS_FILE), "maybe").expect("written");
        fs::write(directory.join(HAPTICS_FILE), "off\n").expect("written");
        let settings = SettingsStore::in_directory(&directory).load();
        assert_eq!(settings.paint, PaintSelection::default());
        assert!(settings.effects, "anything but off is on");
        assert!(!settings.haptics);
    }

    #[test]
    fn reads_the_browser_versions_json() {
        let directory = temporary_directory("browser");
        fs::create_dir_all(&directory).expect("created");
        fs::write(
            directory.join(PAINT_FILE),
            r##"{"id":"blue","customColor":"#ff00ff"}"##,
        )
        .expect("written");
        let settings = SettingsStore::in_directory(&directory).load();
        assert_eq!(settings.paint.id, PaintId::Blue);
    }
}
