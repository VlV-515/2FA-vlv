//! The JSON backup of LastPass Authenticator.

use std::collections::HashMap;

use serde_json::Value;

use crate::model::APPLE_EPOCH;
use crate::{base32, trim, Account, Algorithm, Folder};

/// What a backup contains.
#[derive(Clone, Debug, Default)]
pub struct Backup {
    /// Accounts in the order LastPass shows them.
    pub accounts: Vec<Account>,
    /// Folders the user made.
    pub folders: Vec<Folder>,
    /// Entries that cannot produce codes.
    pub skipped: usize,
}

/// The file is not a backup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidFile;

/// LastPass folder 0 is "other accounts" and folder 1 mirrors favorites. Both exist here already.
const BUILT_IN_FOLDERS: [i64; 2] = [0, 1];

/// Reads a backup. A broken entry is skipped and counted; the rest is kept.
pub fn parse(data: &[u8]) -> Result<Backup, InvalidFile> {
    let file: Value = serde_json::from_slice(data).map_err(|_| InvalidFile)?;
    let entries = file["accounts"].as_array().ok_or(InvalidFile)?;
    let mut backup = Backup::default();

    let mut folders = HashMap::new();
    for entry in file["folders"].as_array().into_iter().flatten() {
        if let (Some(id), Some(name)) = (integer(&entry["id"]), entry["name"].as_str()) {
            if !BUILT_IN_FOLDERS.contains(&id) {
                let folder = Folder::new(name);
                folders.insert(id, folder.id);
                backup.folders.push(folder);
            }
        }
    }

    let mut sorted: Vec<(i64, &Value)> = entries
        .iter()
        .enumerate()
        .map(|(index, e)| (integer(&e["folderData"]["position"]).unwrap_or(index as i64), e))
        .collect();
    sorted.sort_by_key(|(position, _)| *position);

    for (_, entry) in sorted {
        let text = |keys: [&str; 2]| {
            trim(keys.iter().find_map(|key| entry[key].as_str()).unwrap_or_default()).to_owned()
        };
        let Some(secret) = entry["secret"].as_str().filter(|s| base32::is_valid(s)) else {
            backup.skipped += 1;
            continue;
        };
        let mut account = Account::new(
            &text(["issuerName", "originalIssuerName"]),
            &text(["userName", "originalUserName"]),
            &base32::normalize(secret),
        );
        account.algorithm = Algorithm::from_name(entry["algorithm"].as_str().unwrap_or_default());
        account.digits =
            integer(&entry["digits"]).filter(|digits| (4..=10).contains(digits)).unwrap_or(6);
        account.period = integer(&entry["timeStep"]).filter(|step| *step > 0).unwrap_or(30);
        account.is_favorite = entry["isFavorite"].as_bool().unwrap_or(false);
        account.folder_id =
            integer(&entry["folderData"]["folderId"]).and_then(|id| folders.get(&id).copied());
        if let Some(created) = entry["creationTimestamp"].as_f64().filter(|time| *time > 0.0) {
            account.created_at = created - APPLE_EPOCH;
        }
        backup.accounts.push(account);
    }
    Ok(backup)
}

/// An integer, also when it is written as `30.0` or `"30"`.
fn integer(value: &Value) -> Option<i64> {
    value
        .as_i64()
        .or_else(|| value.as_f64().filter(|n| n.fract() == 0.0).map(|n| n as i64))
        .or_else(|| value.as_str()?.trim().parse().ok())
}
