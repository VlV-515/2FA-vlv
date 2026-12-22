//! Touch ID, Apple Watch or password in front of the codes.

use std::ptr::NonNull;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use block2::RcBlock;
use objc2::runtime::Bool;
use objc2_app_kit::{
    NSEvent, NSEventMask, NSWorkspace, NSWorkspaceScreensDidSleepNotification,
    NSWorkspaceWillSleepNotification,
};
use objc2_foundation::{NSError, NSNotification, NSString};
use objc2_local_authentication::{LAContext, LAError, LAPolicy};
use tauri::{AppHandle, Manager};
use twofa_core::text;

use crate::model::Model;

static LAST_USE: Mutex<Option<Instant>> = Mutex::new(None);
/// Each new countdown makes the previous one stop.
static COUNTDOWN: AtomicU64 = AtomicU64::new(0);

fn last_use() -> Instant {
    let last = *LAST_USE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    last.unwrap_or_else(Instant::now)
}

fn touch() {
    *LAST_USE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Instant::now());
}

/// Watches the use of the app and the sleep of the Mac. Call once, on the main thread.
pub fn install(app: &AppHandle) {
    let mask = NSEventMask::KeyDown
        | NSEventMask::LeftMouseDown
        | NSEventMask::MouseMoved
        | NSEventMask::ScrollWheel;
    let on_event = RcBlock::new(|event: NonNull<NSEvent>| {
        touch();
        event.as_ptr()
    });
    // SAFETY: the block returns the event it received. The monitor lives as long as the app.
    std::mem::forget(unsafe {
        NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &on_event)
    });

    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    // SAFETY: constant strings of AppKit.
    let names =
        unsafe { [NSWorkspaceScreensDidSleepNotification, NSWorkspaceWillSleepNotification] };
    for name in names {
        let app = app.clone();
        let on_sleep = RcBlock::new(move |_: NonNull<NSNotification>| lock(&app));
        // SAFETY: AppKit posts these on the main thread. The observer lives as long as the app.
        std::mem::forget(unsafe {
            center.addObserverForName_object_queue_usingBlock(Some(name), None, None, &on_sleep)
        });
    }
}

/// Hides the codes, if the user turned the lock on.
pub fn lock(app: &AppHandle) {
    let model = app.state::<Model>();
    if model.settings().lock_enabled && !model.is_locked() {
        model.set_locked(true, false);
        crate::refresh(app);
    }
}

/// Starts counting the time without use again.
pub fn restart_countdown(app: &AppHandle) {
    touch();
    let turn = COUNTDOWN.fetch_add(1, Ordering::Relaxed) + 1;
    let model = app.state::<Model>();
    let settings = model.settings();
    let minutes = u64::try_from(settings.auto_lock_minutes).unwrap_or(0);
    if !settings.lock_enabled || minutes == 0 || model.is_locked() {
        return;
    }
    let limit = Duration::from_secs(minutes * 60);
    let app = app.clone();
    std::thread::spawn(move || loop {
        let left = limit.saturating_sub(last_use().elapsed());
        if COUNTDOWN.load(Ordering::Relaxed) != turn {
            return;
        }
        if left.is_zero() {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || lock(&handle));
            return;
        }
        std::thread::sleep(left);
    });
}

/// Asks macOS who is there. Main thread only.
pub fn unlock(app: &AppHandle) {
    let model = app.state::<Model>();
    if !model.is_locked() || !model.start_authenticating() {
        return;
    }
    // SAFETY: a new context without parameters.
    let context = unsafe { LAContext::new() };
    let policy = LAPolicy::DeviceOwnerAuthentication;
    // SAFETY: the context is valid.
    if let Err(error) = unsafe { context.canEvaluatePolicy_error(policy) } {
        // A Mac without a password has nothing to ask for. Any other reason keeps the lock.
        finish(app, error.code() == LAError::PasscodeNotSet.0);
        return;
    }
    let reason = NSString::from_str(text(model.settings().language, "unlockReason"));
    let handle = app.clone();
    // The block keeps the context alive until macOS answers.
    let kept = context.clone();
    let reply = RcBlock::new(move |success: Bool, _: *mut NSError| {
        let _ = &kept;
        let app = handle.clone();
        let _ = handle.run_on_main_thread(move || finish(&app, success.as_bool()));
    });
    // SAFETY: the reply may run on any thread; it only sends work to the main one.
    unsafe { context.evaluatePolicy_localizedReason_reply(policy, &reason, &reply) };
}

fn finish(app: &AppHandle, success: bool) {
    app.state::<Model>().set_locked(!success, !success);
    if success {
        restart_countdown(app);
    }
    crate::refresh(app);
}
