//! The list of accounts and folders: order, sections, search and imports.

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use uuid::Uuid;

use crate::lastpass::Backup;
use crate::{trim, Account, Folder};

/// Accounts and folders, in the order of the user.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Accounts {
    /// Every account.
    pub accounts: Vec<Account>,
    /// Every folder.
    pub folders: Vec<Folder>,
}

/// What a section groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionKind {
    /// Favorites, from any folder.
    Favorites,
    /// One folder.
    Folder(Uuid),
    /// Accounts without a folder.
    Unfiled,
}

/// A titled part of the list.
#[derive(Clone, Debug)]
pub struct Section<'a> {
    /// What it groups.
    pub kind: SectionKind,
    /// Its accounts.
    pub accounts: Vec<&'a Account>,
}

/// Result of an import.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ImportSummary {
    /// New accounts.
    pub added: usize,
    /// Accounts that were already here.
    pub duplicates: usize,
    /// Entries that cannot produce codes.
    pub skipped: usize,
}

impl Accounts {
    /// Finds an account.
    pub fn get(&self, id: Uuid) -> Option<&Account> {
        self.accounts.iter().find(|account| account.id == id)
    }

    fn get_mut(&mut self, id: Uuid) -> Option<&mut Account> {
        self.accounts.iter_mut().find(|account| account.id == id)
    }

    /// Adds an account unless it already exists. Returns whether it was added.
    pub fn add(&mut self, account: Account) -> bool {
        let new = !self.accounts.iter().any(|known| known.is_duplicate(&account));
        if new {
            self.accounts.push(account);
        }
        new
    }

    /// Replaces the account with the same identifier.
    pub fn update(&mut self, account: Account) {
        if let Some(known) = self.get_mut(account.id) {
            *known = account;
        }
    }

    /// Removes an account.
    pub fn delete(&mut self, id: Uuid) {
        self.accounts.retain(|account| account.id != id);
    }

    /// Adds to favorites, or removes from them.
    pub fn toggle_favorite(&mut self, id: Uuid) {
        if let Some(account) = self.get_mut(id) {
            account.is_favorite = !account.is_favorite;
        }
    }

    /// Moves an account to a folder, or out of all of them.
    pub fn set_folder(&mut self, id: Uuid, folder: Option<Uuid>) {
        if let Some(account) = self.get_mut(id) {
            account.folder_id = folder;
        }
    }

    /// Advances the counter of a counter-based account.
    pub fn next_code(&mut self, id: Uuid) {
        if let Some(account) = self.get_mut(id) {
            account.counter = account.counter.saturating_add(1);
        }
    }

    /// Adds a folder. Returns whether the name was valid.
    pub fn add_folder(&mut self, name: &str) -> bool {
        let name = trim(name);
        if !name.is_empty() {
            self.folders.push(Folder::new(name));
        }
        !name.is_empty()
    }

    /// Renames a folder; an empty name changes nothing.
    pub fn rename_folder(&mut self, id: Uuid, name: &str) {
        let name = trim(name);
        if let Some(folder) = self.folders.iter_mut().find(|f| f.id == id && !name.is_empty()) {
            folder.name = name.into();
        }
    }

    /// Removes a folder. Its accounts stay, without a folder.
    pub fn delete_folder(&mut self, id: Uuid) {
        self.folders.retain(|folder| folder.id != id);
        for account in self.accounts.iter_mut().filter(|a| a.folder_id == Some(id)) {
            account.folder_id = None;
        }
    }

    /// Moves a folder to a position in the list.
    pub fn move_folder(&mut self, id: Uuid, to: usize) {
        if let Some(from) = self.folders.iter().position(|folder| folder.id == id) {
            let folder = self.folders.remove(from);
            self.folders.insert(to.min(self.folders.len()), folder);
        }
    }

    /// Moves an account to a position inside its own section. The other sections keep their order.
    pub fn move_account(&mut self, id: Uuid, to: usize) {
        let sections = self.sections("");
        let Some(section) = sections.iter().find(|s| s.accounts.iter().any(|a| a.id == id)) else {
            return;
        };
        let mut order: Vec<Uuid> = section.accounts.iter().map(|account| account.id).collect();
        let members: HashSet<Uuid> = order.iter().copied().collect();
        order.retain(|other| *other != id);
        order.insert(to.min(order.len()), id);

        let mut moved = order.into_iter().filter_map(|id| self.get(id).cloned());
        let accounts = self
            .accounts
            .iter()
            .map(|account| {
                let next = members.contains(&account.id).then(|| moved.next()).flatten();
                next.unwrap_or_else(|| account.clone())
            })
            .collect();
        self.accounts = accounts;
    }

    /// Adds what is new in a backup. Folders with the same name are joined.
    pub fn merge(&mut self, backup: Backup) -> ImportSummary {
        let mut folders = HashMap::new();
        for folder in backup.folders {
            let name = folder.name.to_lowercase();
            let known = self.folders.iter().find(|known| known.name.to_lowercase() == name);
            let known = known.map(|known| known.id);
            folders.insert(folder.id, known.unwrap_or(folder.id));
            if known.is_none() {
                self.folders.push(folder);
            }
        }
        let mut summary = ImportSummary { skipped: backup.skipped, ..Default::default() };
        for mut account in backup.accounts {
            account.folder_id = account.folder_id.and_then(|id| folders.get(&id).copied());
            if self.add(account) {
                summary.added += 1;
            } else {
                summary.duplicates += 1;
            }
        }
        summary
    }

    /// The list as it is shown: favorites, folders and the rest. A search hides empty folders.
    pub fn sections(&self, query: &str) -> Vec<Section<'_>> {
        let query = trim(query).to_lowercase();
        let matches = |a: &Account| {
            query.is_empty()
                || a.issuer.to_lowercase().contains(&query)
                || a.name.to_lowercase().contains(&query)
        };
        let known = |id: Uuid| self.folders.iter().any(|folder| folder.id == id);
        let section = |kind: SectionKind| Section {
            kind,
            accounts: self
                .accounts
                .iter()
                .filter(|account| match kind {
                    SectionKind::Favorites => account.is_favorite,
                    SectionKind::Folder(id) => {
                        !account.is_favorite && account.folder_id == Some(id)
                    }
                    SectionKind::Unfiled => {
                        !account.is_favorite && !account.folder_id.is_some_and(known)
                    }
                })
                .filter(|account| matches(account))
                .collect(),
        };
        let folders = self.folders.iter().map(|folder| SectionKind::Folder(folder.id));
        std::iter::once(SectionKind::Favorites)
            .chain(folders)
            .chain([SectionKind::Unfiled])
            .map(section)
            .filter(|section| {
                let folder = matches!(section.kind, SectionKind::Folder(_));
                !section.accounts.is_empty() || (folder && query.is_empty())
            })
            .collect()
    }
}
