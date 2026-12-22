//! The only web pages the app can open, always in the default browser.

use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};
use serde::Deserialize;

/// A link of the About section.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Link {
    Profile,
    Project,
    Sourceforge,
    Releases,
    License,
}

impl Link {
    fn url(self) -> &'static str {
        match self {
            Self::Profile => "https://github.com/VlV-515",
            Self::Project => "https://github.com/VlV-515/2FA-vlv",
            Self::Sourceforge => "https://sourceforge.net/projects/2fa-vlv/",
            Self::Releases => "https://github.com/VlV-515/2FA-vlv/releases",
            Self::License => "https://github.com/VlV-515/2FA-vlv/blob/main/LICENSE",
        }
    }

    /// Opens the page.
    pub fn open(self) {
        if let Some(url) = NSURL::URLWithString(&NSString::from_str(self.url())) {
            NSWorkspace::sharedWorkspace().openURL(&url);
        }
    }
}
