//! Accounts and folders, with the field names of the vault file.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize, Serializer};
use uuid::Uuid;

use crate::base32;

/// Seconds between 1970 and 2001, where Swift dates start.
pub(crate) const APPLE_EPOCH: f64 = 978_307_200.0;

/// How the code of an account changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// With the clock.
    #[default]
    Totp,
    /// With a counter.
    Hotp,
    /// With the clock, five letters, as Steam does.
    Steam,
}

/// Hash behind the codes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
#[allow(missing_docs)]
pub enum Algorithm {
    #[default]
    Sha1,
    Sha256,
    Sha512,
}

impl Algorithm {
    /// Reads a name in any case; unknown names mean SHA1, the default of the standard.
    pub fn from_name(name: &str) -> Self {
        match name.to_uppercase().as_str() {
            "SHA256" => Self::Sha256,
            "SHA512" => Self::Sha512,
            _ => Self::Sha1,
        }
    }
}

/// Swift writes identifiers in upper case.
fn upper<S: Serializer>(id: &Uuid, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(&format_args!("{:X}", id.hyphenated()))
}

fn upper_option<S: Serializer>(id: &Option<Uuid>, serializer: S) -> Result<S::Ok, S::Error> {
    match id {
        Some(id) => upper(id, serializer),
        None => serializer.serialize_none(),
    }
}

/// A login with its secret key.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    /// Identifier in the vault and in the Keychain.
    #[serde(serialize_with = "upper")]
    pub id: Uuid,
    /// The service, such as GitHub.
    pub issuer: String,
    /// The login in that service.
    pub name: String,
    /// Base32 key. Empty in the file when the Keychain holds it.
    pub secret: String,
    /// How the code changes.
    pub kind: Kind,
    /// Hash behind the codes.
    pub algorithm: Algorithm,
    /// Length of the code.
    pub digits: i64,
    /// Seconds each code lasts.
    pub period: i64,
    /// Next counter value, for counter-based accounts.
    pub counter: i64,
    /// Whether it is listed first.
    pub is_favorite: bool,
    /// Its folder, if any.
    #[serde(
        rename = "folderID",
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "upper_option"
    )]
    pub folder_id: Option<Uuid>,
    /// Seconds since 2001.
    pub created_at: f64,
}

/// Never shows the secret, so it cannot end up in a log.
impl std::fmt::Debug for Account {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Account").field("id", &self.id).finish_non_exhaustive()
    }
}

impl Account {
    /// An account with the usual values: a six-digit code every 30 seconds.
    pub fn new(issuer: &str, name: &str, secret: &str) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        Self {
            id: Uuid::new_v4(),
            issuer: issuer.into(),
            name: name.into(),
            secret: secret.into(),
            kind: Kind::Totp,
            algorithm: Algorithm::Sha1,
            digits: 6,
            period: 30,
            counter: 0,
            is_favorite: false,
            folder_id: None,
            created_at: now.as_secs_f64() - APPLE_EPOCH,
        }
    }

    /// The service, or the login when there is no service.
    pub fn title(&self) -> &str {
        if self.issuer.is_empty() {
            &self.name
        } else {
            &self.issuer
        }
    }

    /// The login, unless it is already the title.
    pub fn subtitle(&self) -> &str {
        if self.issuer.is_empty() {
            ""
        } else {
            &self.name
        }
    }

    /// Same service, login and key.
    pub fn is_duplicate(&self, other: &Self) -> bool {
        base32::normalize(&self.secret) == base32::normalize(&other.secret)
            && self.issuer.to_lowercase() == other.issuer.to_lowercase()
            && self.name.to_lowercase() == other.name.to_lowercase()
    }
}

/// A named group of accounts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    /// Identifier that accounts point to.
    #[serde(serialize_with = "upper")]
    pub id: Uuid,
    /// Visible name.
    pub name: String,
}

impl Folder {
    /// A folder with a new identifier.
    pub fn new(name: &str) -> Self {
        Self { id: Uuid::new_v4(), name: name.into() }
    }
}
