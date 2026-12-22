//! The windows. Each one exists only while it is open, to keep the background app light.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSColor, NSEvent, NSScreen, NSWindow, NSWindowCollectionBehavior,
};
use objc2_foundation::{NSPoint, NSString};
use tauri::utils::config::Color;
use tauri::{
    AppHandle, Emitter, LogicalPosition, Manager, Rect, TitleBarStyle, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent, Wry,
};
use twofa_core::{text, Settings, Theme};

use crate::model::{Model, Request};

pub const MAIN: &str = "main";
pub const SETTINGS: &str = "settings";
pub const POPOVER: &str = "popover";
const POPOVER_SIZE: (f64, f64) = (400.0, 520.0);

type Builder<'a> = WebviewWindowBuilder<'a, Wry, AppHandle>;

fn report(what: &str, result: tauri::Result<()>) {
    if let Err(error) = result {
        eprintln!("{what}: {error}");
    }
}

fn builder<'a>(app: &'a AppHandle, label: &str, page: &str) -> Builder<'a> {
    let theme = app.state::<Model>().settings().theme;
    WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
        .title(title(label, &app.state::<Model>().settings()))
        .theme(window_theme(theme))
        // Rows are dragged with the pointer; the native file drop would take those events.
        .disable_drag_drop_handler()
        // Shown until the page paints: the background of the theme in `src/app.css`.
        .background_color(match (theme, system_is_dark()) {
            (Theme::Light, _) | (Theme::System, false) => Color(0xfc, 0xfc, 0xfc, 0xff),
            _ => Color(0x0b, 0x0e, 0x14, 0xff),
        })
}

fn title(label: &str, settings: &Settings) -> &'static str {
    if label == SETTINGS {
        text(settings.language, "settings")
    } else {
        "2FA-vlv"
    }
}

fn window_theme(theme: Theme) -> Option<tauri::Theme> {
    match theme {
        Theme::Dark => Some(tauri::Theme::Dark),
        Theme::Light => Some(tauri::Theme::Light),
        Theme::System => None,
    }
}

fn system_is_dark() -> bool {
    MainThreadMarker::new().is_some_and(|marker| {
        let appearance = NSApplication::sharedApplication(marker).effectiveAppearance();
        appearance.name().to_string().contains("Dark")
    })
}

/// The AppKit side of a window. Main thread only.
fn native(window: &WebviewWindow) -> Option<&NSWindow> {
    MainThreadMarker::new()?;
    let pointer = window.ns_window().ok()?.cast::<NSWindow>();
    // SAFETY: Tauri gives the NSWindow of a live window, and `window` outlives the reference.
    unsafe { pointer.as_ref() }
}

fn focus(window: &WebviewWindow) -> tauri::Result<()> {
    window.unminimize()?;
    window.show()?;
    window.set_focus()
}

/// Opens the list of accounts, or brings it to the front.
pub fn show_main(app: &AppHandle) {
    close_popover(app);
    report(MAIN, try_show_main(app));
}

fn try_show_main(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(MAIN) {
        return focus(&window);
    }
    let window = builder(app, MAIN, "index.html")
        .inner_size(420.0, 640.0)
        .min_inner_size(360.0, 420.0)
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(LogicalPosition::new(16.0, 24.0))
        .center()
        .build()?;
    if app.state::<Model>().is_real() {
        if let Some(native) = native(&window) {
            // The name of the Swift version, so the window opens where the user left it.
            let name = NSString::from_str("MainWindow");
            native.setFrameUsingName(&name);
            native.setFrameAutosaveName(&name);
        }
    }
    let handle = app.clone();
    window.on_window_event(move |event| match event {
        // As with a native sheet: finish or cancel the form first.
        WindowEvent::CloseRequested { api, .. } if handle.state::<Model>().is_editing() => {
            api.prevent_close();
        }
        WindowEvent::Destroyed => handle.state::<Model>().set_editing(false),
        _ => {}
    });
    window.set_focus()
}

/// Opens the main window and asks it for something.
pub fn request(app: &AppHandle, request: Request) {
    app.state::<Model>().set_request(request);
    show_main(app);
    report(MAIN, app.emit_to(MAIN, "request", ()));
}

/// What the global shortcut does.
pub fn toggle_main(app: &AppHandle) {
    let Some(marker) = MainThreadMarker::new() else { return };
    let application = NSApplication::sharedApplication(marker);
    let window = app.get_webview_window(MAIN);
    match window.filter(|w| w.is_visible().unwrap_or(false) && application.isActive()) {
        Some(window) => {
            // A form with unsaved data is kept; otherwise the web view goes away.
            if !app.state::<Model>().is_editing() {
                report(MAIN, window.close());
            }
            application.hide(None);
        }
        None => show_main(app),
    }
}

/// Opens the settings at a section, or brings them to the front.
pub fn show_settings(app: &AppHandle, pane: &str) {
    close_popover(app);
    report(SETTINGS, try_show_settings(app, pane));
}

fn try_show_settings(app: &AppHandle, pane: &str) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(SETTINGS) {
        window.emit_to(SETTINGS, "pane", pane)?;
        return focus(&window);
    }
    builder(app, SETTINGS, &format!("index.html#settings/{pane}"))
        .inner_size(700.0, 560.0)
        .resizable(false)
        .maximizable(false)
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .center()
        .build()?
        .set_focus()
}

/// The click that closes the popover by taking its focus also reaches the icon.
static CLOSED: Mutex<Option<Instant>> = Mutex::new(None);

/// Opens or closes the small list under the menu bar icon.
pub fn toggle_popover(app: &AppHandle, icon: Rect) {
    let closed = *CLOSED.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if app.get_webview_window(POPOVER).is_some() {
        close_popover(app);
    } else if closed.is_none_or(|time| time.elapsed() > Duration::from_millis(400)) {
        report(POPOVER, show_popover(app, icon));
    }
}

fn show_popover(app: &AppHandle, icon: Rect) -> tauri::Result<()> {
    let window = builder(app, POPOVER, "index.html#popover")
        .inner_size(POPOVER_SIZE.0, POPOVER_SIZE.1)
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .accept_first_mouse(true)
        .visible(false)
        .build()?;
    let handle = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Focused(false)) {
            close_popover(&handle);
        }
    });
    if let Some(native) = native(&window) {
        round(native);
        place(native, icon);
    }
    window.show()?;
    window.set_focus()
}

fn round(window: &NSWindow) {
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setHasShadow(true);
    // Also over the full-screen app where the icon was clicked.
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::MoveToActiveSpace
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    if let Some(view) = window.contentView() {
        view.setWantsLayer(true);
        if let Some(layer) = view.layer() {
            layer.setCornerRadius(14.0);
            layer.setMasksToBounds(true);
        }
    }
}

/// Centers the popover under the icon, inside the screen where the click was.
fn place(window: &NSWindow, icon: Rect) {
    let Some(marker) = MainThreadMarker::new() else { return };
    let mouse = NSEvent::mouseLocation();
    let screens = NSScreen::screens(marker);
    let holds = |screen: &NSScreen| {
        let f = screen.frame();
        (f.origin.x..=f.origin.x + f.size.width).contains(&mouse.x)
            && (f.origin.y..=f.origin.y + f.size.height).contains(&mouse.y)
    };
    let Some(screen) = screens.iter().find(|s| holds(s)).or_else(|| NSScreen::mainScreen(marker))
    else {
        return;
    };
    let scale = screen.backingScaleFactor();
    let icon_width = icon.size.to_logical::<f64>(scale).width;
    let icon_center = icon.position.to_logical::<f64>(scale).x + icon_width / 2.0;
    let area = screen.visibleFrame();
    let last = area.origin.x + area.size.width - POPOVER_SIZE.0 - 8.0;
    let x = (icon_center - POPOVER_SIZE.0 / 2.0).min(last).max(area.origin.x + 8.0);
    window.setFrameTopLeftPoint(NSPoint::new(x, area.origin.y + area.size.height - 6.0));
}

pub fn close_popover(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(POPOVER) {
        *CLOSED.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Instant::now());
        report(POPOVER, window.destroy());
    }
}

/// Applies the language and the theme to the open windows.
pub fn update(app: &AppHandle) {
    let settings = app.state::<Model>().settings();
    for (label, window) in app.webview_windows() {
        let result = window
            .set_title(title(&label, &settings))
            .and_then(|()| window.set_theme(window_theme(settings.theme)));
        report(&label, result);
    }
}
