//! QR codes from an image or from the screen.

use std::path::Path;
use std::process::Command;

use objc2::runtime::AnyObject;
use objc2_core_image::{
    CIDetector, CIDetectorAccuracy, CIDetectorAccuracyHigh, CIDetectorTypeQRCode, CIImage,
    CIQRCodeFeature,
};
use objc2_foundation::{NSDictionary, NSString, NSURL};

/// The text of every QR code in an image.
pub fn read(path: &Path) -> Vec<String> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    // SAFETY: documented constants and plain calls; the options hold the expected types.
    unsafe {
        let Some(image) = CIImage::imageWithContentsOfURL(&url) else { return Vec::new() };
        let accuracy: &AnyObject = CIDetectorAccuracyHigh;
        let options = NSDictionary::from_slices(&[CIDetectorAccuracy], &[accuracy]);
        let detector =
            CIDetector::detectorOfType_context_options(CIDetectorTypeQRCode, None, Some(&options));
        let Some(detector) = detector else { return Vec::new() };
        let features = detector.featuresInImage(&image);
        let texts = features.iter().filter_map(|feature| {
            let code = feature.downcast::<CIQRCodeFeature>().ok()?;
            Some(code.messageString()?.to_string())
        });
        texts.collect()
    }
}

/// Lets the user select a part of the screen. Nothing when cancelled. Blocks until then.
pub fn capture() -> Option<Vec<String>> {
    // The picture holds a secret key: a private folder, removed on drop.
    let folder = tempfile::tempdir().ok()?;
    let path = folder.path().join("qr.png");
    Command::new("/usr/sbin/screencapture").args(["-i", "-x"]).arg(&path).status().ok()?;
    path.exists().then(|| read(&path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_code_of_an_image() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
        let link = "otpauth://totp/Example:ana?secret=JBSWY3DPEHPK3PXP&issuer=Example";
        assert_eq!(read(&folder.join("tests/qr.png")), [link]);
        assert!(read(&folder.join("icons/tray.png")).is_empty());
        assert!(read(&folder.join("missing.png")).is_empty());
    }
}
