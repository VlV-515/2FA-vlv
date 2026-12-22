//! Opening at login, through `SMAppService`.

use objc2_service_management::{SMAppService, SMAppServiceStatus};
use serde::Serialize;

/// What macOS says about the login item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LoginItem {
    Off,
    On,
    /// The user has to allow it in System Settings.
    Approval,
}

/// Current status.
pub fn status() -> LoginItem {
    // SAFETY: plain property reads on the shared service of this app.
    match unsafe { SMAppService::mainAppService().status() } {
        SMAppServiceStatus::Enabled => LoginItem::On,
        SMAppServiceStatus::RequiresApproval => LoginItem::Approval,
        _ => LoginItem::Off,
    }
}

/// Registers or unregisters the app; does nothing when it already matches.
pub fn set(on: bool) -> Result<(), String> {
    // A loose binary, as in development, cannot be a login item.
    let packaged = std::env::current_exe()
        .is_ok_and(|path| path.to_string_lossy().contains(".app/Contents/MacOS/"));
    if !packaged || on == (status() != LoginItem::Off) {
        return Ok(());
    }
    // SAFETY: both calls only take the shared service of this app.
    let done = unsafe {
        let service = SMAppService::mainAppService();
        if on {
            service.registerAndReturnError()
        } else {
            service.unregisterAndReturnError()
        }
    };
    match (done, status()) {
        // macOS also reports an error while it waits for approval.
        (Err(error), LoginItem::Off) => Err(error.localizedDescription().to_string()),
        _ => Ok(()),
    }
}
