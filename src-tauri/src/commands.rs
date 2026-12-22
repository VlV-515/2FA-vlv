//! What the interface can ask for. While the app is locked, nothing about the accounts goes out.

use std::path::PathBuf;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSWorkspace};
use objc2_foundation::{NSArray, NSString, NSURL};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use twofa_core::{
    base32, brand, lastpass, otp, text, uri, Account, Algorithm, Folder, Kind, Problem,
    SectionKind, Settings, Uuid,
};

use crate::links::Link;
use crate::login_item::{self, LoginItem};
use crate::model::{now, Codes, Failure, Model, Request};
use crate::{clipboard, hotkey, lock, menus, qr, windows};

type Outcome = Result<(), Failure>;

/// What every window knows. Mirrored in `src/lib/types.ts`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    settings: Settings,
    locked: bool,
    unlock_failed: bool,
    problem: Option<Problem>,
    hot_key_taken: bool,
    login_item: LoginItem,
    vault_path: PathBuf,
    version: String,
}

fn snapshot(app: &AppHandle) -> State {
    let model = app.state::<Model>();
    State {
        settings: model.settings(),
        locked: model.is_locked(),
        unlock_failed: model.unlock_failed(),
        problem: model.problem(),
        hot_key_taken: model.hot_key_taken(),
        login_item: login_item::status(),
        vault_path: model.vault_path(),
        version: app.package_info().version.to_string(),
    }
}

/// Sends the state to the open windows, which ask for the list again.
pub fn emit_state(app: &AppHandle) {
    if !app.webview_windows().is_empty() {
        if let Err(error) = app.emit("state", snapshot(app)) {
            eprintln!("state: {error}");
        }
    }
}

fn change(app: &AppHandle, change: impl FnOnce(&mut twofa_core::Accounts)) -> Outcome {
    app.state::<Model>().change(change)?;
    crate::refresh(app);
    Ok(())
}

#[tauri::command]
pub fn state(app: AppHandle) -> State {
    snapshot(&app)
}

// The list

/// A titled part of the list.
#[derive(Serialize)]
pub struct SectionView {
    /// `favorites`, `unfiled` or the identifier of a folder.
    id: String,
    /// Name of the folder, if it is one.
    name: Option<String>,
    accounts: Vec<Row>,
}

/// An account without its secret.
#[derive(Serialize)]
struct Row {
    id: Uuid,
    title: String,
    subtitle: String,
    kind: Kind,
    period: i64,
    /// `#rrggbb`
    badge: String,
    dark_letter: bool,
}

/// The accounts that match a search. `total` tells an empty vault from a search without results.
#[derive(Serialize)]
pub struct List {
    total: usize,
    sections: Vec<SectionView>,
}

#[tauri::command]
pub fn list(app: AppHandle, query: &str) -> List {
    let row = |account: &&Account| {
        let badge = brand::badge(account.title());
        Row {
            id: account.id,
            title: account.title().into(),
            subtitle: account.subtitle().into(),
            kind: account.kind,
            period: account.period.max(1),
            badge: format!("#{:06x}", badge.background),
            dark_letter: badge.dark_letter,
        }
    };
    let list = app.state::<Model>().read(|list| {
        let sections = list.sections(query).into_iter().map(|section| {
            let (id, name) = match section.kind {
                SectionKind::Favorites => ("favorites".into(), None),
                SectionKind::Unfiled => ("unfiled".into(), None),
                SectionKind::Folder(id) => {
                    let folder = list.folders.iter().find(|folder| folder.id == id);
                    (id.to_string(), folder.map(|folder| folder.name.clone()))
                }
            };
            SectionView { id, name, accounts: section.accounts.iter().map(row).collect() }
        });
        List { total: list.accounts.len(), sections: sections.collect() }
    });
    list.unwrap_or(List { total: 0, sections: Vec::new() })
}

#[tauri::command]
pub fn codes(app: AppHandle) -> Codes {
    app.state::<Model>().codes()
}

#[tauri::command]
pub fn reveal(app: AppHandle, id: Uuid) -> Codes {
    let model = app.state::<Model>();
    model.reveal(id);
    model.codes()
}

/// Copies the current code. Returns false when there is none.
pub fn copy(app: &AppHandle, id: Uuid) -> bool {
    let model = app.state::<Model>();
    let code = model.read(|list| otp::code(list.get(id)?, now())).flatten();
    let settings = model.settings();
    let seconds = u64::try_from(settings.clear_clipboard_seconds).ok();
    if let Some(code) = &code {
        clipboard::copy(app, code, seconds.filter(|_| settings.clear_clipboard));
    }
    code.is_some()
}

#[tauri::command]
pub fn copy_code(app: AppHandle, id: Uuid) -> bool {
    copy(&app, id)
}

#[tauri::command]
pub fn next_code(app: AppHandle, id: Uuid) -> Outcome {
    change(&app, |list| list.next_code(id))
}

#[tauri::command]
pub fn move_account(app: AppHandle, id: Uuid, to: usize) -> Outcome {
    change(&app, |list| list.move_account(id, to))
}

#[tauri::command]
pub fn account_menu(window: WebviewWindow, id: Uuid) {
    if let Err(error) = menus::show_account_menu(&window, id) {
        eprintln!("menu: {error}");
    }
}

#[tauri::command]
pub fn delete_account(app: AppHandle, id: Uuid) -> Outcome {
    change(&app, |list| list.delete(id))
}

// The form

/// The fields of the form.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Draft {
    /// Missing for a new account.
    id: Option<Uuid>,
    issuer: String,
    name: String,
    secret: String,
    kind: Kind,
    algorithm: Algorithm,
    digits: i64,
    period: i64,
    counter: i64,
    is_favorite: bool,
    folder_id: Option<Uuid>,
}

impl Draft {
    fn from_account(account: &Account, id: Option<Uuid>) -> Self {
        Self {
            id,
            issuer: account.issuer.clone(),
            name: account.name.clone(),
            secret: account.secret.clone(),
            kind: account.kind,
            algorithm: account.algorithm,
            digits: account.digits,
            period: account.period,
            counter: account.counter,
            is_favorite: account.is_favorite,
            folder_id: account.folder_id,
        }
    }

    fn fill(self, account: &mut Account) {
        let steam = self.kind == Kind::Steam;
        account.issuer = self.issuer.trim().into();
        account.name = self.name.trim().into();
        account.secret = base32::normalize(&self.secret);
        account.kind = self.kind;
        account.algorithm = if steam { Algorithm::Sha1 } else { self.algorithm };
        account.digits = if steam { 5 } else { self.digits.clamp(4, 10) };
        account.period = self.period.max(1);
        account.counter = self.counter.max(0);
        account.is_favorite = self.is_favorite;
        account.folder_id = self.folder_id;
    }
}

#[tauri::command]
pub fn account(app: AppHandle, id: Uuid) -> Option<Draft> {
    app.state::<Model>()
        .read(|list| list.get(id).map(|account| Draft::from_account(account, Some(id))))
        .flatten()
}

#[tauri::command]
pub fn is_valid_secret(secret: &str) -> bool {
    base32::is_valid(secret)
}

#[tauri::command]
pub fn save_account(app: AppHandle, draft: Draft) -> Outcome {
    if !base32::is_valid(&draft.secret) {
        return Err(Failure::new("secretInvalid"));
    }
    let added = app.state::<Model>().change(|list| {
        match draft.id.and_then(|id| list.get(id).cloned()) {
            Some(mut account) => {
                draft.fill(&mut account);
                list.update(account);
                true
            }
            None => {
                let mut account = Account::new("", "", "");
                draft.fill(&mut account);
                list.add(account)
            }
        }
    })?;
    if !added {
        return Err(Failure::new("duplicateAccount"));
    }
    crate::refresh(&app);
    Ok(())
}

#[tauri::command]
pub fn read_link(link: &str) -> Result<Draft, Failure> {
    let account = uri::parse(link).map_err(|_| Failure::new("uriInvalid"))?;
    Ok(Draft::from_account(&account, None))
}

fn read_codes(texts: &[String]) -> Result<Option<Draft>, Failure> {
    if texts.is_empty() {
        return Err(Failure::new("qrNotFound"));
    }
    let account = texts.iter().find_map(|text| uri::parse(text).ok());
    let account = account.ok_or(Failure::new("qrNotOTP"))?;
    Ok(Some(Draft::from_account(&account, None)))
}

/// Reads the QR code of an image file. Nothing when cancelled.
#[tauri::command]
pub async fn choose_image(window: WebviewWindow) -> Result<Option<Draft>, Failure> {
    let dialog = window
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("Images", &["png", "jpg", "jpeg", "heic", "gif", "tiff", "tif", "webp", "bmp"]);
    let Some(path) = dialog.blocking_pick_file().and_then(|file| file.into_path().ok()) else {
        return Ok(None);
    };
    read_codes(&qr::read(&path))
}

/// Reads a QR code from the screen. Nothing when cancelled.
#[tauri::command]
pub async fn capture_screen(app: AppHandle) -> Result<Option<Draft>, Failure> {
    // The form would be in the way of the selection.
    let _ = app.run_on_main_thread(|| {
        if let Some(marker) = MainThreadMarker::new() {
            NSApplication::sharedApplication(marker).hide(None);
        }
    });
    std::thread::sleep(std::time::Duration::from_millis(250));
    let texts = qr::capture();
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || windows::show_main(&handle));
    texts.map_or(Ok(None), |texts| read_codes(&texts))
}

// Folders

/// The vault writes identifiers in capitals, as the Swift version. Here they all look the same, so
/// the form can match the folder of an account.
#[derive(Serialize)]
pub struct FolderView {
    id: Uuid,
    name: String,
}

#[tauri::command]
pub fn folders(app: AppHandle) -> Vec<FolderView> {
    let view = |folder: &Folder| FolderView { id: folder.id, name: folder.name.clone() };
    app.state::<Model>().read(|list| list.folders.iter().map(view).collect()).unwrap_or_default()
}

#[tauri::command]
pub fn add_folder(app: AppHandle, name: &str) -> Outcome {
    change(&app, |list| {
        list.add_folder(name);
    })
}

#[tauri::command]
pub fn rename_folder(app: AppHandle, id: Uuid, name: &str) -> Outcome {
    change(&app, |list| list.rename_folder(id, name))
}

#[tauri::command]
pub fn delete_folder(app: AppHandle, id: Uuid) -> Outcome {
    change(&app, |list| list.delete_folder(id))
}

#[tauri::command]
pub fn move_folder(app: AppHandle, id: Uuid, to: usize) -> Outcome {
    change(&app, |list| list.move_folder(id, to))
}

// Import

/// Asks for a LastPass backup and adds what is new. The main window shows the result.
pub fn import(app: &AppHandle) {
    windows::show_main(app);
    let model = app.state::<Model>();
    if model.is_locked() || model.problem().is_some_and(Problem::blocks) {
        return;
    }
    let title = text(model.settings().language, "importPanelMessage");
    let mut dialog = app.dialog().file().set_title(title).add_filter("JSON", &["json"]);
    if let Some(window) = app.get_webview_window(windows::MAIN) {
        dialog = dialog.set_parent(&window);
    }
    let handle = app.clone();
    dialog.pick_file(move |file| {
        let Some(path) = file.and_then(|file| file.into_path().ok()) else { return };
        let app = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            let backup = std::fs::read(path).ok().and_then(|data| lastpass::parse(&data).ok());
            let request = match backup.map(|b| app.state::<Model>().change(|list| list.merge(b))) {
                Some(Ok(summary)) => Request::Imported { summary },
                Some(Err(failure)) => {
                    let _ = app.emit_to(windows::MAIN, "failure", failure);
                    return;
                }
                None => Request::ImportFailed,
            };
            crate::refresh(&app);
            windows::request(&app, request);
        });
    });
}

#[tauri::command]
pub fn import_backup(app: AppHandle) {
    import(&app);
}

// Settings

/// Turns the global shortcut on or off to match the settings.
pub fn apply_hot_key(app: &AppHandle) {
    let model = app.state::<Model>();
    model.set_hot_key_taken(!hotkey::set(model.settings().global_hot_key));
}

#[tauri::command]
pub fn set_setting(app: AppHandle, key: &str, value: Value) -> Outcome {
    let model = app.state::<Model>();
    // Otherwise the lock could be turned off without passing it.
    if model.is_locked() {
        return Err(Failure::new("lockedTitle"));
    }
    model.set(key, value)?;
    match key {
        "language" => {
            menus::update(&app);
            windows::update(&app);
        }
        "theme" => windows::update(&app),
        "showMenuBarIcon" => menus::update(&app),
        "globalHotKey" => apply_hot_key(&app),
        "lockEnabled" | "autoLockMinutes" => lock::restart_countdown(&app),
        _ => {}
    }
    crate::refresh(&app);
    Ok(())
}

#[tauri::command]
pub fn set_login_item(app: AppHandle, on: bool) -> Outcome {
    let result = login_item::set(on);
    crate::refresh(&app);
    result.map_err(|detail| Failure { key: "launchAtLoginFailed", detail })
}

#[tauri::command]
pub fn lock_now(app: AppHandle) {
    lock::lock(&app);
}

#[tauri::command]
pub fn unlock(app: AppHandle) {
    lock::unlock(&app);
}

/// Reads the vault again, after the user fixed what was wrong.
#[tauri::command]
pub fn reload(app: AppHandle) {
    app.state::<Model>().reload();
    crate::refresh(&app);
}

// Windows

#[tauri::command]
pub fn take_request(app: AppHandle) -> Option<Request> {
    let model = app.state::<Model>();
    // Kept for later: the lock comes first.
    if model.is_locked() {
        None
    } else {
        model.take_request()
    }
}

/// While a form is open, the window stays open too.
#[tauri::command]
pub fn set_editing(app: AppHandle, editing: bool) {
    app.state::<Model>().set_editing(editing);
}

#[tauri::command]
pub fn show(app: AppHandle, window: &str) {
    match window {
        windows::MAIN => windows::show_main(&app),
        _ => windows::show_settings(&app, "general"),
    }
}

#[tauri::command]
pub fn close_popover(app: AppHandle) {
    windows::close_popover(&app);
}

#[tauri::command]
pub fn open_link(link: Link) {
    link.open();
}

#[tauri::command]
pub fn reveal_vault(app: AppHandle) {
    let path = app.state::<Model>().vault_path();
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    NSWorkspace::sharedWorkspace().activateFileViewerSelectingURLs(&NSArray::from_slice(&[&*url]));
}
