//! The menu bar of the app, the icon next to the clock and the menu of each account.

use tauri::image::Image;
use tauri::menu::{ContextMenu, Menu, MenuBuilder, MenuItem, PredefinedMenuItem, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{include_image, AppHandle, Emitter, Manager, WebviewWindow, Wry};
use twofa_core::{text, Uuid};

use crate::model::{Model, Request};
use crate::{commands, lock, update, windows};

const TRAY: &str = "main";
const ICON: Image<'_> = include_image!("icons/tray.png");
/// Separates the parts of the identifiers of the account menu.
const SEPARATOR: char = '/';

fn item(
    app: &AppHandle,
    id: &str,
    key: &'static str,
    keys: Option<&str>,
) -> tauri::Result<MenuItem<Wry>> {
    let language = app.state::<Model>().settings().language;
    MenuItem::with_id(app, id, text(language, key), true, keys)
}

/// "Check for Updates...", or the version found.
fn update_item(app: &AppHandle) -> tauri::Result<MenuItem<Wry>> {
    let language = app.state::<Model>().settings().language;
    match update::version(app) {
        Some(version) => {
            let title = text(language, "updateTo").replace("{version}", &version);
            MenuItem::with_id(app, "update", title, true, None::<&str>)
        }
        None => item(app, "check-update", "checkForUpdates", None),
    }
}

/// Builds the menus again, in the current language, and shows or removes the icon.
pub fn update(app: &AppHandle) {
    let result = main_menu(app).and_then(|menu| app.set_menu(menu)).and_then(|_| update_tray(app));
    if let Err(error) = result {
        eprintln!("menus: {error}");
    }
}

fn main_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let language = app.state::<Model>().settings().language;
    let t = |key| Some(text(language, key));
    let application = SubmenuBuilder::new(app, "2FA-vlv")
        .item(&item(app, "about", "about", None)?)
        .item(&update_item(app)?)
        .separator()
        .item(&item(app, "settings", "preferences", Some("Cmd+,"))?)
        .separator()
        .item(&PredefinedMenuItem::hide(app, t("hideApp"))?)
        .separator()
        .item(&item(app, "quit", "quit", Some("Cmd+Q"))?)
        .build()?;
    let file = SubmenuBuilder::new(app, text(language, "file"))
        .item(&item(app, "add", "addAccountMenu", Some("Cmd+N"))?)
        .item(&item(app, "import", "importLastPass", Some("Cmd+I"))?)
        .item(&item(app, "folders", "manageFolders", None)?)
        .separator()
        .item(&item(app, "lock", "lockNow", Some("Cmd+L"))?)
        .build()?;
    let edit = SubmenuBuilder::new(app, text(language, "edit"))
        .item(&PredefinedMenuItem::undo(app, t("undo"))?)
        .item(&PredefinedMenuItem::redo(app, t("redo"))?)
        .separator()
        .item(&PredefinedMenuItem::cut(app, t("cut"))?)
        .item(&PredefinedMenuItem::copy(app, t("copy"))?)
        .item(&PredefinedMenuItem::paste(app, t("paste"))?)
        .item(&PredefinedMenuItem::select_all(app, t("selectAll"))?)
        .build()?;
    let window = SubmenuBuilder::new(app, text(language, "window"))
        .item(&PredefinedMenuItem::minimize(app, t("minimize"))?)
        .item(&PredefinedMenuItem::close_window(app, t("closeWindow"))?)
        .build()?;
    MenuBuilder::new(app).items(&[&application, &file, &edit, &window]).build()
}

fn update_tray(app: &AppHandle) -> tauri::Result<()> {
    if !app.state::<Model>().settings().show_menu_bar_icon {
        windows::close_popover(app);
        app.remove_tray_by_id(TRAY);
        return Ok(());
    }
    let menu = MenuBuilder::new(app)
        .item(&item(app, "show", "showApp", None)?)
        .item(&item(app, "lock", "lockNow", None)?)
        .separator()
        .item(&item(app, "settings", "preferences", None)?)
        .item(&item(app, "about", "about", None)?)
        .item(&update_item(app)?)
        .separator()
        .item(&item(app, "quit", "quit", None)?)
        .build()?;
    if let Some(tray) = app.tray_by_id(TRAY) {
        return tray.set_menu(Some(menu));
    }
    TrayIconBuilder::with_id(TRAY)
        .icon_templated(ICON)
        .tooltip("2FA-vlv")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } = event
            {
                windows::toggle_popover(tray.app_handle(), rect);
            }
        })
        .build(app)?;
    Ok(())
}

/// Shows the menu of an account at the pointer.
pub fn show_account_menu(window: &WebviewWindow, id: Uuid) -> tauri::Result<()> {
    let app = window.app_handle();
    let model = app.state::<Model>();
    let found = model.read(|list| {
        let account = list.get(id)?;
        Some((account.is_favorite, account.folder_id, list.folders.clone()))
    });
    let Some((is_favorite, current, folders)) = found.flatten() else { return Ok(()) };
    let language = model.settings().language;
    // The window is part of the identifier: the question before deleting appears where it was asked.
    let name = |action: &str| [window.label(), action, &id.to_string()].join("/");

    let mut folder_menu = SubmenuBuilder::new(app, text(language, "moveToFolder"))
        .check(name("folder"), text(language, "noFolder"));
    if current.is_some() {
        folder_menu = SubmenuBuilder::new(app, text(language, "moveToFolder"))
            .text(name("folder"), text(language, "noFolder"));
    }
    for folder in folders {
        let id = format!("{}{SEPARATOR}{}", name("folder"), folder.id);
        folder_menu = if current == Some(folder.id) {
            folder_menu.check(id, folder.name)
        } else {
            folder_menu.text(id, folder.name)
        };
    }
    let favorite = if is_favorite { "removeFromFavorites" } else { "addToFavorites" };
    let menu = MenuBuilder::new(app)
        .text(name("copy"), text(language, "copyCode"))
        .text(name("favorite"), text(language, favorite))
        .item(&folder_menu.build()?)
        .separator()
        .text(name("edit"), text(language, "editAccount"))
        .text(name("delete"), text(language, "delete"))
        .build()?;
    menu.popup(window.as_ref().window())
}

/// Runs the item of any menu.
pub fn act(app: &AppHandle, item: &str) {
    match item {
        "show" => windows::show_main(app),
        "add" => windows::request(app, Request::Add),
        "folders" => windows::request(app, Request::Folders),
        "import" => commands::import(app),
        "lock" => lock::lock(app),
        "settings" => windows::show_settings(app, "general"),
        "about" => windows::show_settings(app, "about"),
        "update" => windows::show_settings(app, "about"),
        "check-update" => {
            update::look_now(app);
            windows::show_settings(app, "about");
        }
        "quit" => app.exit(0),
        _ => act_on_account(app, item),
    }
}

fn act_on_account(app: &AppHandle, item: &str) {
    let mut parts = item.split(SEPARATOR);
    let (Some(window), Some(action)) = (parts.next(), parts.next()) else { return };
    let Some(id) = parts.next().and_then(|id| id.parse::<Uuid>().ok()) else { return };
    let folder = parts.next().and_then(|id| id.parse::<Uuid>().ok());
    let model = app.state::<Model>();
    let result = match action {
        "copy" => {
            if commands::copy(app, id) {
                let _ = app.emit_to(window, "copied", id);
            }
            return;
        }
        "edit" => return windows::request(app, Request::Edit { id }),
        "delete" => {
            let _ = app.emit_to(window, "delete", id);
            return;
        }
        "favorite" => model.change(|list| list.toggle_favorite(id)),
        "folder" => model.change(|list| list.set_folder(id, folder)),
        _ => return,
    };
    if let Err(failure) = result {
        let _ = app.emit_to(window, "failure", failure);
    }
    crate::refresh(app);
}
