//! What the user chose for Dapple itself.

pub mod commands;
mod store;

use serde::{Deserialize, Serialize};
use tauri::Theme;
use ts_rs::TS;

pub use self::store::PreferenceStore;

/// The fewest backups that can be kept. With none, the last save couldn't be taken back.
const FEWEST_BACKUPS: u16 = 1;

/// The most backups that can be kept. The list would be too long to find anything in it.
const MOST_BACKUPS: u16 = 100;

/// Light or dark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Appearance {
    /// Whatever Windows uses.
    #[default]
    Windows,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

impl Appearance {
    /// What Tauri calls it. It has no name for following Windows.
    pub fn theme(self) -> Option<Theme> {
        match self {
            Self::Windows => None,
            Self::Light => Some(Theme::Light),
            Self::Dark => Some(Theme::Dark),
        }
    }
}

/// The colours of the window. Each one has a light and a dark side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ColourTheme {
    /// Black, white and greys.
    #[default]
    Plain,
    /// Greys with a blue ink.
    Blue,
    /// The green of the logo.
    Leaf,
    /// Everforest.
    Everforest,
    /// Tokyo Night.
    TokyoNight,
    /// Catppuccin, Latte and Mocha.
    Catppuccin,
    /// Gruvbox.
    Gruvbox,
    /// Nord.
    Nord,
    /// Rosé Pine.
    RosePine,
}

/// Which file is open after the start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum StartFile {
    /// The one that komorebi uses.
    #[default]
    Komorebi,
    /// The one that was open last.
    Last,
}

/// What the user chose for Dapple itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default, rename_all = "camelCase")]
#[ts(export)]
pub struct Preferences {
    /// Light or dark.
    pub appearance: Appearance,
    /// The colours of the window.
    pub theme: ColourTheme,
    /// Whether komorebi shows changes before they are saved.
    pub shows_changes: bool,
    /// Whether settings also show their names in the file.
    pub shows_names: bool,
    /// Which file is open after the start.
    pub start_file: StartFile,
    /// How many backups of a file are kept besides the first one.
    pub kept_backups: u16,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            appearance: Appearance::default(),
            theme: ColourTheme::default(),
            shows_changes: true,
            shows_names: true,
            start_file: StartFile::default(),
            kept_backups: 10,
        }
    }
}

impl Preferences {
    /// The same with a number of backups that is allowed. The file can be changed by hand.
    fn within_limits(self) -> Self {
        Self {
            kept_backups: self.kept_backups.clamp(FEWEST_BACKUPS, MOST_BACKUPS),
            ..self
        }
    }
}
