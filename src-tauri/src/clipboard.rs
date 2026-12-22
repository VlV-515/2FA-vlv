//! Copied codes: hidden from clipboard managers, and gone after a while.

use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::Duration;

use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
use objc2_foundation::{NSArray, NSData, NSString};
use tauri::AppHandle;

/// Clipboard managers, Paste vlv among them, skip what carries this type.
const CONCEALED: &str = "org.nspasteboard.ConcealedType";
const NOTHING: isize = -1;

/// Change count of the clipboard when it holds a code that must be cleared.
static PENDING: AtomicIsize = AtomicIsize::new(NOTHING);

/// Copies a code. With `seconds`, clears it later unless something else was copied.
pub fn copy(app: &AppHandle, code: &str, seconds: Option<u64>) {
    let board = NSPasteboard::generalPasteboard();
    let concealed = NSString::from_str(CONCEALED);
    // SAFETY: a constant string of AppKit.
    let text = unsafe { NSPasteboardTypeString };
    board.clearContents();
    // SAFETY: without an owner, nobody is asked for the data later.
    unsafe { board.declareTypes_owner(&NSArray::from_slice(&[text, &concealed]), None) };
    board.setString_forType(&NSString::from_str(code), text);
    board.setData_forType(Some(&NSData::new()), &concealed);

    let Some(seconds) = seconds else {
        PENDING.store(NOTHING, Ordering::Relaxed);
        return;
    };
    let stamp = board.changeCount();
    PENDING.store(stamp, Ordering::Relaxed);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(seconds));
        let _ = app.run_on_main_thread(move || {
            if PENDING.load(Ordering::Relaxed) == stamp {
                clear_pending();
            }
        });
    });
}

/// Clears the code if it is still there. Also called when the app quits.
pub fn clear_pending() {
    let stamp = PENDING.swap(NOTHING, Ordering::Relaxed);
    let board = NSPasteboard::generalPasteboard();
    if stamp != NOTHING && board.changeCount() == stamp {
        board.clearContents();
    }
}
