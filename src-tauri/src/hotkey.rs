//! The global shortcut ⌃⌥⌘2, through the Carbon API, which has no replacement in AppKit.

use std::cell::{Cell, OnceCell};
use std::ffi::c_void;
use std::ptr;

type OSStatus = i32;
type Handler = extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> OSStatus;

#[repr(C)]
struct EventHotKeyID {
    signature: u32,
    id: u32,
}

#[repr(C)]
struct EventTypeSpec {
    class: u32,
    kind: u32,
}

const CLASS_KEYBOARD: u32 = u32::from_be_bytes(*b"keyb");
const HOT_KEY_PRESSED: u32 = 5;
const KEY_2: u32 = 0x13;
const CONTROL_OPTION_COMMAND: u32 = 0x1000 | 0x0800 | 0x0100;
/// Fails when another app has the same shortcut, instead of sharing it.
const EXCLUSIVE: u32 = 1;

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn GetApplicationEventTarget() -> *mut c_void;
    fn InstallEventHandler(
        target: *mut c_void,
        handler: Handler,
        type_count: usize,
        types: *const EventTypeSpec,
        user_data: *mut c_void,
        out: *mut *mut c_void,
    ) -> OSStatus;
    fn RegisterEventHotKey(
        key_code: u32,
        modifiers: u32,
        id: EventHotKeyID,
        target: *mut c_void,
        options: u32,
        out: *mut *mut c_void,
    ) -> OSStatus;
    fn UnregisterEventHotKey(hot_key: *mut c_void) -> OSStatus;
}

thread_local! {
    static ACTION: OnceCell<Box<dyn Fn()>> = const { OnceCell::new() };
    static REGISTERED: Cell<*mut c_void> = const { Cell::new(ptr::null_mut()) };
}

/// The app has a single shortcut, so the event needs no inspection.
extern "C" fn on_event(_: *mut c_void, _: *mut c_void, _: *mut c_void) -> OSStatus {
    ACTION.with(|action| {
        if let Some(run) = action.get() {
            run();
        }
    });
    0
}

/// Sets what the shortcut does. Call once, on the main thread.
pub fn install(action: impl Fn() + 'static) {
    if ACTION.with(|cell| cell.set(Box::new(action))).is_err() {
        return;
    }
    let types = EventTypeSpec { class: CLASS_KEYBOARD, kind: HOT_KEY_PRESSED };
    // SAFETY: `types` is copied by the call and `on_event` has the expected signature.
    unsafe {
        InstallEventHandler(
            GetApplicationEventTarget(),
            on_event,
            1,
            &types,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
}

/// Turns the shortcut on or off. Returns false when macOS did not give it. Main thread only.
pub fn set(on: bool) -> bool {
    let current = REGISTERED.get();
    if on != current.is_null() {
        return true;
    }
    if !on {
        // SAFETY: it came from RegisterEventHotKey and is released once.
        unsafe { UnregisterEventHotKey(current) };
        REGISTERED.set(ptr::null_mut());
        return true;
    }
    let id = EventHotKeyID { signature: u32::from_be_bytes(*b"2FA!"), id: 1 };
    let mut hot_key = ptr::null_mut();
    // SAFETY: `hot_key` is a valid out pointer.
    let status = unsafe {
        RegisterEventHotKey(
            KEY_2,
            CONTROL_OPTION_COMMAND,
            id,
            GetApplicationEventTarget(),
            EXCLUSIVE,
            &mut hot_key,
        )
    };
    REGISTERED.set(hot_key);
    status == 0
}
