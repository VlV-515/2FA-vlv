//! Preferences, with the keys and values of the Swift version plus the theme.

use serde::{Deserialize, Serialize};

/// Language of the interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[allow(missing_docs)]
pub enum Language {
    #[default]
    English,
    Spanish,
}

/// Colors of the interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[allow(missing_docs)]
pub enum Theme {
    /// Follows macOS, as the Swift version did.
    #[default]
    System,
    Dark,
    Light,
}

/// Every preference. The serialized names are the stored keys.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    /// Language of the interface.
    pub language: Language,
    /// Colors of the interface.
    pub theme: Theme,
    /// Codes stay hidden until clicked.
    pub hide_codes: bool,
    /// Secrets go to the Keychain instead of the file.
    pub use_keychain: bool,
    /// Touch ID or password before showing the codes.
    pub lock_enabled: bool,
    /// Minutes without use before locking; 0 is never.
    pub auto_lock_minutes: i64,
    /// Copied codes leave the clipboard.
    pub clear_clipboard: bool,
    /// Seconds before that.
    pub clear_clipboard_seconds: i64,
    /// Icon in the menu bar.
    pub show_menu_bar_icon: bool,
    /// ⌃⌥⌘2 from any app.
    pub global_hot_key: bool,
    /// Looks for new versions on its own.
    pub auto_update: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::English,
            theme: Theme::System,
            hide_codes: false,
            use_keychain: true,
            lock_enabled: false,
            auto_lock_minutes: 5,
            clear_clipboard: true,
            clear_clipboard_seconds: 30,
            show_menu_bar_icon: true,
            global_hot_key: false,
            auto_update: true,
        }
    }
}
