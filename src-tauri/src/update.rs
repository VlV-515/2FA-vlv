//! Finds, downloads and installs new versions of the app from its published releases.
//!
//! This is the only network code of the app, and nothing about the accounts is sent. Every package
//! must be signed with the key whose public half is in `tauri.conf.json`, for the version it claims
//! to be. Without that key and an address this module does nothing.
//! The state lives here, not in a page: the settings can close in the middle.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

use crate::model::{Failure, Model};
use crate::{menus, windows};

const CHECK_TIMEOUT: Duration = Duration::from_secs(20);
const LOOK_EVERY: Duration = Duration::from_secs(6 * 3600);
/// How often it sees whether it is time to look, or whether the preference changed.
const TICK: Duration = Duration::from_secs(300);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// Nothing is known, or the last search failed.
    #[default]
    Idle,
    /// Looking because the user asked.
    Checking,
    /// The user asked, and this is the newest version.
    Latest,
    Found,
    Downloading,
    /// Downloaded and verified. It waits for the user.
    Ready,
    Installing,
}

/// What the interface shows. Mirrored in `src/lib/types.ts`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Status {
    phase: Phase,
    version: Option<String>,
    /// Markdown.
    notes: String,
    percent: u8,
    error: Option<Failure>,
}

#[derive(Default)]
struct State {
    status: Status,
    update: Option<Update>,
    /// The downloaded package, verified.
    package: Vec<u8>,
}

/// The state of the search and the installation.
#[derive(Default)]
pub struct Updates(Mutex<State>);

fn lock(updates: &Updates) -> MutexGuard<'_, State> {
    updates.0.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Version waiting for the user, if any.
pub fn version(app: &AppHandle) -> Option<String> {
    lock(&app.state::<Updates>()).status.version.clone()
}

/// Changes the state and tells the windows and the menus.
fn change<T>(app: &AppHandle, work: impl FnOnce(&mut State) -> T) -> T {
    let (result, new_version) = {
        let updates = app.state::<Updates>();
        let mut state = lock(&updates);
        let before = state.status.version.clone();
        let result = work(&mut state);
        (result, before != state.status.version)
    };
    if let Err(error) = app.emit("update", ()) {
        eprintln!("update: {error}");
    }
    if new_version {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || menus::update(&handle));
    }
    result
}

/// Only a packaged app with a key and an address can replace itself.
fn available(app: &AppHandle) -> bool {
    let Some(updater) = app.config().plugins.0.get("updater") else { return false };
    let has_key = updater["pubkey"].as_str().is_some_and(|key| !key.is_empty());
    let has_address = updater["endpoints"].as_array().is_some_and(|list| !list.is_empty());
    let packaged = std::env::current_exe()
        .is_ok_and(|exe| exe.ancestors().any(|p| p.extension().is_some_and(|e| e == "app")));
    has_key && has_address && packaged
}

fn failed(error: Error) -> Failure {
    let key = match error {
        Error::Reqwest(_) | Error::Network(_) | Error::ReleaseNotFound => "updateNetworkError",
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignedVersionMismatch { .. }
        | Error::MissingSignedVersion => "updateSignatureError",
        _ => "updateError",
    };
    Failure { key, detail: error.to_string() }
}

/// Newest release, or `None` when this is the newest or there is none for this processor.
async fn find(app: &AppHandle) -> Result<Option<Update>, Failure> {
    if !available(app) {
        return Err(Failure::new("updateOff"));
    }
    let updater = app.updater_builder().timeout(CHECK_TIMEOUT).build().map_err(failed)?;
    match updater.check().await {
        Ok(Some(mut update)) => {
            // The limit is for the question, not for a download over a slow connection.
            update.timeout = None;
            Ok(Some(update))
        }
        Ok(None) | Err(Error::TargetNotFound(_) | Error::TargetsNotFound(_)) => Ok(None),
        Err(error) => Err(failed(error)),
    }
}

/// Looks for a new version. Unless the user asked, it says nothing when there is none or it fails.
async fn look(app: &AppHandle, asked: bool) {
    let busy = change(app, |state| {
        // One already on its way is not looked for again.
        let busy = matches!(
            state.status.phase,
            Phase::Checking | Phase::Downloading | Phase::Ready | Phase::Installing
        );
        if asked && !busy {
            state.status.phase = Phase::Checking;
            state.status.error = None;
        }
        busy
    });
    if busy {
        return;
    }
    let found = find(app).await;
    change(app, |state| finish_look(state, asked, found));
}

fn finish_look(state: &mut State, asked: bool, found: Result<Option<Update>, Failure>) {
    let phase = state.status.phase;
    // Something the user asked for started meanwhile, and that one answers.
    if matches!(phase, Phase::Downloading | Phase::Ready | Phase::Installing)
        || (!asked && phase == Phase::Checking)
    {
        return;
    }
    match found {
        Ok(Some(update)) => {
            state.status = Status {
                phase: Phase::Found,
                version: Some(update.version.clone()),
                notes: update.body.clone().unwrap_or_default(),
                ..Status::default()
            };
            state.update = Some(update);
        }
        Ok(None) => {
            let phase = if asked { Phase::Latest } else { Phase::Idle };
            *state = State { status: Status { phase, ..Status::default() }, ..State::default() };
        }
        Err(failure) if asked => {
            // What was found before is still good.
            state.status.phase = if state.update.is_some() { Phase::Found } else { Phase::Idle };
            state.status.error = Some(failure);
        }
        Err(_) => {}
    }
}

/// Looks when the app opens and every six hours, unless the user turned it off.
pub fn keep_looking(app: AppHandle) {
    if !available(&app) {
        return;
    }
    std::thread::spawn(move || {
        let mut last: Option<SystemTime> = None;
        loop {
            // Wall time, so sleeping counts. A clock set back must not stop the searches.
            let due = last.is_none_or(|last| last.elapsed().map_or(true, |age| age >= LOOK_EVERY));
            if due && app.state::<Model>().settings().auto_update {
                last = Some(SystemTime::now());
                tauri::async_runtime::block_on(look(&app, false));
            }
            std::thread::sleep(TICK);
        }
    });
}

/// Looks because the user asked, without waiting for the answer.
pub fn look_now(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move { look(&app, true).await });
}

async fn download(app: &AppHandle, update: &Update) -> Result<Vec<u8>, Error> {
    let (mut done, mut last) = (0u64, 0u8);
    update
        .download(
            |size, total| {
                done += size as u64;
                let percent = total.filter(|t| *t > 0).map_or(0, |t| (done * 100 / t).min(100));
                if percent as u8 != last {
                    last = percent as u8;
                    change(app, |state| state.status.percent = last);
                }
            },
            || {},
        )
        .await
}

fn stop(app: &AppHandle, phase: Phase, failure: Failure) {
    change(app, |state| {
        state.status.phase = phase;
        state.status.error = Some(failure);
    });
}

#[tauri::command]
pub fn update_status(app: AppHandle) -> Status {
    lock(&app.state::<Updates>()).status.clone()
}

#[tauri::command]
pub fn check_update(app: AppHandle) {
    look_now(&app);
}

/// Downloads the version found if it is missing, replaces the app and opens the new one.
#[tauri::command]
pub async fn install_update(app: AppHandle) {
    let start = change(&app, |state| {
        let ready = match state.status.phase {
            Phase::Found => false,
            Phase::Ready => true,
            _ => return None,
        };
        let update = state.update.clone()?;
        state.status.phase = if ready { Phase::Installing } else { Phase::Downloading };
        (state.status.percent, state.status.error) = (0, None);
        Some((update, ready, std::mem::take(&mut state.package)))
    });
    let Some((update, ready, mut package)) = start else { return };
    if !ready {
        package = match download(&app, &update).await {
            Ok(package) => package,
            Err(error) => return stop(&app, Phase::Found, failed(error)),
        };
        // Settings closed or a form open: restarting now would be a surprise, so it waits.
        let watched = app.get_webview_window(windows::SETTINGS).is_some()
            && !app.state::<Model>().is_editing();
        if !watched {
            lock(&app.state::<Updates>()).package = package;
            change(&app, |state| state.status.phase = Phase::Ready);
            return;
        }
        change(&app, |state| state.status.phase = Phase::Installing);
    }
    match update.install(&package) {
        Ok(()) => app.request_restart(),
        Err(error) => {
            lock(&app.state::<Updates>()).package = package;
            stop(&app, Phase::Ready, failed(error));
        }
    }
}
