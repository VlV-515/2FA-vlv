//! The state shared by the windows, the menus and the shortcut.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::Value;
use twofa_core::vault::SaveError;
use twofa_core::{otp, Accounts, ImportSummary, Problem, Settings, Uuid, Vault};

use crate::defaults::{self, Defaults};
use crate::keychain::Keychain;

const NAME: &str = "2FA-vlv";
const SERVICE: &str = "dev.vlv.2fa-vlv";
/// How long a hidden code stays visible after a click.
const REVEAL_SECONDS: f64 = 10.0;

/// Something that did not work: a key of the text table and what macOS said.
#[derive(Clone, Debug, Serialize)]
pub struct Failure {
    pub key: &'static str,
    pub detail: String,
}

impl Failure {
    pub fn new(key: &'static str) -> Self {
        Self { key, detail: String::new() }
    }
}

impl From<SaveError> for Failure {
    fn from(error: SaveError) -> Self {
        let detail = match error {
            SaveError::Blocked => String::new(),
            SaveError::Write(reason) => reason,
        };
        Self { key: "saveFailed", detail }
    }
}

/// Something the main window has to show, kept until it asks for it.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Request {
    Add,
    Edit { id: Uuid },
    Folders,
    Imported { summary: ImportSummary },
    ImportFailed,
}

/// Where the data is. `TWOFA_DATA_DIR` moves all of it, to test without touching the real data.
struct Place {
    file: PathBuf,
    service: String,
    suite: Option<String>,
}

impl Place {
    fn find() -> Self {
        if let Some(folder) = std::env::var_os("TWOFA_DATA_DIR").filter(|f| !f.is_empty()) {
            let service = format!("{SERVICE}.test");
            let file = PathBuf::from(folder).join("vault.json");
            return Self { file, suite: Some(service.clone()), service };
        }
        let home = std::env::home_dir().unwrap_or_default();
        let file = home.join("Library/Application Support").join(NAME).join("vault.json");
        Self { file, service: SERVICE.into(), suite: None }
    }
}

pub struct Model(Mutex<Inner>);

struct Inner {
    suite: Option<String>,
    settings: Settings,
    vault: Vault<Keychain>,
    locked: bool,
    unlock_failed: bool,
    authenticating: bool,
    revealed: HashMap<Uuid, f64>,
    editing: bool,
    hot_key_taken: bool,
    request: Option<Request>,
}

/// Seconds since 1970.
pub fn now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64()
}

impl Model {
    /// Reads the preferences and the vault.
    pub fn load() -> Self {
        let Place { file, service, suite } = Place::find();
        let settings = Defaults::open(suite.as_deref()).load();
        let vault = Vault::open(file, Keychain(service), settings.use_keychain);
        Self(Mutex::new(Inner {
            suite,
            locked: settings.lock_enabled,
            settings,
            vault,
            unlock_failed: false,
            authenticating: false,
            revealed: HashMap::new(),
            editing: false,
            hot_key_taken: false,
            request: None,
        }))
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the data is the one of the user.
    pub fn is_real(&self) -> bool {
        self.inner().suite.is_none()
    }

    pub fn settings(&self) -> Settings {
        self.inner().settings.clone()
    }

    /// Changes one preference and saves it. The secrets move first when it is about them.
    pub fn set(&self, key: &str, value: Value) -> Result<(), Failure> {
        let mut inner = self.inner();
        let after =
            defaults::with(&inner.settings, key, value).ok_or(Failure::new("saveFailed"))?;
        if after.use_keychain != inner.settings.use_keychain {
            inner.vault.set_use_store(after.use_keychain)?;
        }
        Defaults::open(inner.suite.as_deref()).save_changes(&inner.settings, &after);
        inner.settings = after;
        Ok(())
    }

    pub fn is_locked(&self) -> bool {
        self.inner().locked
    }

    pub fn unlock_failed(&self) -> bool {
        self.inner().unlock_failed
    }

    pub fn set_locked(&self, locked: bool, failed: bool) {
        let mut inner = self.inner();
        (inner.locked, inner.unlock_failed, inner.authenticating) = (locked, failed, false);
        if locked {
            inner.revealed.clear();
            inner.editing = false;
            inner.request = None;
        }
    }

    /// Returns false when macOS is already asking.
    pub fn start_authenticating(&self) -> bool {
        !std::mem::replace(&mut self.inner().authenticating, true)
    }

    /// Reads the accounts. Nothing while the app is locked.
    pub fn read<R>(&self, read: impl FnOnce(&Accounts) -> R) -> Option<R> {
        let inner = self.inner();
        (!inner.locked).then(|| read(inner.vault.accounts()))
    }

    /// Changes the accounts and saves them.
    pub fn change<R>(&self, change: impl FnOnce(&mut Accounts) -> R) -> Result<R, Failure> {
        let mut inner = self.inner();
        if inner.locked {
            return Err(Failure::new("lockedTitle"));
        }
        Ok(inner.vault.change(change)?)
    }

    pub fn reload(&self) {
        self.inner().vault.reload();
    }

    pub fn problem(&self) -> Option<Problem> {
        self.inner().vault.problem()
    }

    pub fn vault_path(&self) -> PathBuf {
        self.inner().vault.path().to_owned()
    }

    /// Shows a hidden code for a moment.
    pub fn reveal(&self, id: Uuid) {
        self.inner().revealed.insert(id, now() + REVEAL_SECONDS);
    }

    /// The codes to show now, and when the next one changes.
    pub fn codes(&self) -> Codes {
        let mut inner = self.inner();
        let now = now();
        inner.revealed.retain(|_, until| *until > now);
        let mut codes = Codes { next: now + 3600.0, codes: HashMap::new() };
        if inner.locked {
            return codes;
        }
        for account in &inner.vault.accounts().accounts {
            let expires = otp::expires_at(account.period, now);
            let revealed = inner.revealed.get(&account.id).copied();
            let hidden = inner.settings.hide_codes && revealed.is_none();
            let code = otp::code(account, now);
            codes.next = codes.next.min(expires).min(revealed.unwrap_or(f64::INFINITY));
            codes.codes.insert(
                account.id,
                Code { valid: code.is_some(), code: code.filter(|_| !hidden), expires },
            );
        }
        codes
    }

    pub fn is_editing(&self) -> bool {
        self.inner().editing
    }

    pub fn set_editing(&self, editing: bool) {
        let mut inner = self.inner();
        inner.editing = editing && !inner.locked;
    }

    pub fn hot_key_taken(&self) -> bool {
        self.inner().hot_key_taken
    }

    pub fn set_hot_key_taken(&self, taken: bool) {
        self.inner().hot_key_taken = taken;
    }

    pub fn set_request(&self, request: Request) {
        self.inner().request = Some(request);
    }

    pub fn take_request(&self) -> Option<Request> {
        self.inner().request.take()
    }
}

#[derive(Serialize)]
pub struct Codes {
    /// Seconds since 1970.
    next: f64,
    codes: HashMap<Uuid, Code>,
}

#[derive(Serialize)]
struct Code {
    valid: bool,
    /// Missing while it is hidden.
    code: Option<String>,
    expires: f64,
}
