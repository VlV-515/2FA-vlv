//! The vault file and where the secret keys are kept.
//!
//! The file and the Keychain item are the ones of the Swift version. Two rules protect them: what
//! could not be read is never written over, and a secret is stored in its new place before it
//! leaves the old one.

use std::collections::HashMap;
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Account, Accounts, Folder};

const VERSION: u32 = 1;

/// Secret keys by account.
pub type Secrets = HashMap<Uuid, String>;

/// A place for the secret keys outside the file: the Keychain.
pub trait SecretStore {
    /// Every secret; empty when nothing was stored yet.
    fn load(&self) -> Result<Secrets, String>;
    /// Replaces every secret.
    fn save(&self, secrets: &Secrets) -> Result<(), String>;
    /// Removes the item.
    fn delete(&self) -> Result<(), String>;
}

/// Something the user has to know about the vault.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Problem {
    /// The file cannot be read. Nothing is written until it can.
    Damaged,
    /// The Keychain did not give the secrets. Nothing is written until it does.
    KeychainLocked,
    /// The Keychain did not take the secrets, so they are in the file.
    KeptInFile,
}

impl Problem {
    /// Whether the accounts are out of reach.
    pub fn blocks(self) -> bool {
        self != Self::KeptInFile
    }
}

/// Why a change was not saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveError {
    /// The vault could not be read, see [`Problem`].
    Blocked,
    /// The file could not be written. The reason comes from macOS.
    Write(String),
}

#[derive(Serialize, Deserialize)]
struct VaultFile {
    version: u32,
    accounts: Vec<Record>,
    folders: Vec<Folder>,
}

#[derive(Serialize, Deserialize)]
struct Record {
    account: Account,
    #[serde(rename = "inlineSecret", default, skip_serializing_if = "Option::is_none")]
    inline_secret: Option<String>,
}

/// Accounts plus the places where they are stored.
pub struct Vault<S> {
    path: PathBuf,
    store: S,
    use_store: bool,
    accounts: Accounts,
    /// What the store holds, when known.
    stored: Option<Secrets>,
    problem: Option<Problem>,
}

impl<S: SecretStore> Vault<S> {
    /// Opens the vault. A missing file is an empty vault.
    pub fn open(path: PathBuf, store: S, use_store: bool) -> Self {
        let accounts = Accounts::default();
        let mut vault = Self { path, store, use_store, accounts, stored: None, problem: None };
        vault.reload();
        vault
    }

    /// Reads everything again.
    pub fn reload(&mut self) {
        self.accounts = Accounts::default();
        self.stored = None;
        self.problem = self.read().err();
    }

    fn read(&mut self) -> Result<(), Problem> {
        let data = match fs::read(&self.path) {
            Ok(data) => data,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            Err(_) => return Err(Problem::Damaged),
        };
        let file: VaultFile = serde_json::from_slice(&data).map_err(|_| Problem::Damaged)?;
        if file.version != VERSION {
            return Err(Problem::Damaged);
        }
        // Asking the Keychain can show a prompt, so only when a secret is missing.
        if file.accounts.iter().any(|record| record.inline_secret.is_none()) {
            self.stored = Some(self.store.load().map_err(|_| Problem::KeychainLocked)?);
        }
        let mut accounts: Vec<Account> = Vec::with_capacity(file.accounts.len());
        for Record { mut account, inline_secret } in file.accounts {
            let stored = || self.stored.as_ref()?.get(&account.id).cloned();
            account.secret = inline_secret.or_else(stored).unwrap_or_default();
            if accounts.iter().any(|known| known.id == account.id) {
                account.id = Uuid::new_v4();
            }
            accounts.push(account);
        }
        self.accounts = Accounts { accounts, folders: file.folders };
        Ok(())
    }

    /// Accounts and folders.
    pub fn accounts(&self) -> &Accounts {
        &self.accounts
    }

    /// What is wrong, if anything.
    pub fn problem(&self) -> Option<Problem> {
        self.problem
    }

    /// Where the file is.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Applies a change and saves it. If it cannot be saved, nothing changes.
    pub fn change<R>(&mut self, change: impl FnOnce(&mut Accounts) -> R) -> Result<R, SaveError> {
        if self.problem.is_some_and(Problem::blocks) {
            return Err(SaveError::Blocked);
        }
        let mut next = self.accounts.clone();
        let result = change(&mut next);
        if next != self.accounts {
            self.save(next, self.use_store)?;
        }
        Ok(result)
    }

    /// Moves the secrets to the Keychain or to the file.
    pub fn set_use_store(&mut self, use_store: bool) -> Result<(), SaveError> {
        if self.problem.is_some_and(Problem::blocks) {
            return Err(SaveError::Blocked);
        }
        self.save(self.accounts.clone(), use_store)?;
        self.use_store = use_store;
        if !use_store {
            // The file already has them; an item that stays behind loses nothing.
            let _ = self.store.delete();
            self.stored = None;
        }
        Ok(())
    }

    fn save(&mut self, next: Accounts, use_store: bool) -> Result<(), SaveError> {
        let secrets = secrets_of(&next);
        let in_store = use_store && {
            // Until the file is written, the old accounts still need their secrets.
            let mut both = secrets_of(&self.accounts);
            both.extend(secrets.clone());
            self.store_secrets(both)
        };
        write_file(&self.path, &next, !in_store)
            .map_err(|error| SaveError::Write(error.to_string()))?;
        if in_store {
            self.store_secrets(secrets);
        }
        self.problem = (use_store && !in_store).then_some(Problem::KeptInFile);
        self.accounts = next;
        Ok(())
    }

    fn store_secrets(&mut self, secrets: Secrets) -> bool {
        if self.stored.as_ref() == Some(&secrets) {
            return true;
        }
        let saved = self.store.save(&secrets).is_ok();
        self.stored = saved.then_some(secrets);
        saved
    }
}

fn secrets_of(accounts: &Accounts) -> Secrets {
    let with_secret = accounts.accounts.iter().filter(|account| !account.secret.is_empty());
    with_secret.map(|account| (account.id, account.secret.clone())).collect()
}

fn write_file(path: &Path, accounts: &Accounts, inline: bool) -> io::Result<()> {
    let record = |account: &Account| {
        let mut account = account.clone();
        let secret = std::mem::take(&mut account.secret);
        Record { account, inline_secret: inline.then_some(secret) }
    };
    let file = VaultFile {
        version: VERSION,
        accounts: accounts.accounts.iter().map(record).collect(),
        folders: accounts.folders.clone(),
    };
    let folder = path.parent().unwrap_or(Path::new("."));
    DirBuilder::new().recursive(true).mode(0o700).create(folder)?;

    // Private from the first byte, and complete before it replaces the previous file.
    let temporary = folder.join(format!(".vault-{}.tmp", Uuid::new_v4()));
    let written = write_private(&temporary, &serde_json::to_vec_pretty(&file)?)
        .and_then(|()| fs::rename(&temporary, path));
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}

fn write_private(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)?;
    file.write_all(data)?;
    file.sync_all()
}
