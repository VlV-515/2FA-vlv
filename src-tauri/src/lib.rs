//! macOS app of 2FA-vlv: windows, menus, Keychain, Touch ID, clipboard and QR codes.
//!
//! The only network code is in `update.rs`. The rules live in `twofa-core`. This crate calls AppKit, Carbon, Core Image and
//! LocalAuthentication, so it needs `unsafe`; every block states why it is sound.
//!
//! All state changes happen on the main thread: Tauri runs synchronous commands, menu events and
//! window events there, and Carbon delivers the shortcut there.
#![warn(clippy::undocumented_unsafe_blocks)]

mod clipboard;
mod commands;
mod defaults;
mod hotkey;
mod keychain;
mod links;
mod lock;
mod login_item;
mod menus;
mod model;
mod qr;
mod update;
mod windows;

use tauri::{AppHandle, Manager, RunEvent};

use model::Model;

/// Starts the app and blocks until it quits.
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .on_menu_event(|app, event| menus::act(app, event.id().as_ref()))
        .invoke_handler(tauri::generate_handler![
            commands::state,
            commands::list,
            commands::codes,
            commands::reveal,
            commands::copy_code,
            commands::next_code,
            commands::move_account,
            commands::account_menu,
            commands::account,
            commands::save_account,
            commands::delete_account,
            commands::is_valid_secret,
            commands::read_link,
            commands::choose_image,
            commands::capture_screen,
            commands::folders,
            commands::add_folder,
            commands::rename_folder,
            commands::delete_folder,
            commands::move_folder,
            commands::import_backup,
            commands::set_setting,
            commands::set_login_item,
            commands::lock_now,
            commands::unlock,
            commands::reload,
            commands::take_request,
            commands::set_editing,
            commands::show,
            commands::close_popover,
            commands::open_link,
            commands::reveal_vault,
            update::update_status,
            update::check_update,
            update::install_update,
        ])
        .setup(|app| {
            app.manage(Model::load());
            app.manage(update::Updates::default());
            let handle = app.handle();
            menus::update(handle);
            lock::install(handle);
            lock::restart_countdown(handle);
            hotkey::install({
                let handle = handle.clone();
                move || windows::toggle_main(&handle)
            });
            commands::apply_hot_key(handle);
            windows::show_main(handle);
            update::keep_looking(handle.clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the bundled configuration is valid");

    app.run(|app, event| match event {
        // Closing the last window leaves the app running.
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        RunEvent::Reopen { has_visible_windows: false, .. } => windows::show_main(app),
        RunEvent::Exit => clipboard::clear_pending(),
        _ => {}
    });
}

/// Tells the open windows that something changed.
fn refresh(app: &AppHandle) {
    commands::emit_state(app);
}
