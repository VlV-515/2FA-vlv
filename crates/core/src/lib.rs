//! Rules of 2FA-vlv: codes, links, imports, the vault and the preferences.
//!
//! Nothing here knows about windows or macOS, so everything can be tested without a screen.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod accounts;
pub mod base32;
pub mod brand;
pub mod lastpass;
mod model;
pub mod otp;
pub mod settings;
pub mod text;
pub mod uri;
pub mod vault;

pub use accounts::{Accounts, ImportSummary, Section, SectionKind};
pub use model::{Account, Algorithm, Folder, Kind};
pub use settings::{Language, Settings, Theme};
pub use text::text;
pub use uuid::Uuid;
pub use vault::{Problem, SecretStore, Vault};

/// Removes the spaces and tabs around a text, as the Swift version did.
pub(crate) fn trim(text: &str) -> &str {
    text.trim_matches(|c: char| {
        matches!(c, '\t' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}')
            || matches!(c, '\u{202f}' | '\u{205f}' | '\u{3000}')
    })
}
