# Installation

## Download

Needs macOS 13 or newer on Apple silicon. Get the ZIP from [Releases](https://github.com/VlV-515/2FA-vlv/releases), unzip it, and move `2FA-vlv.app` to `/Applications`. Quit an older version first; the new one keeps its accounts and settings.

## Build from source

Needs Rust 1.88 or newer, Node.js 22 or newer, and the Xcode Command Line Tools.

```bash
git clone https://github.com/VlV-515/2FA-vlv.git
cd 2FA-vlv
./scripts/package-app.sh
```

The result is `dist/2FA-vlv.app`.

## First launch

The app has no Apple Developer ID and is not notarized. If macOS blocks it, Control-click the app, choose **Open**, and confirm.

macOS may ask for:

- **Keychain access**, when secrets are saved, and once more after an update of an ad-hoc signed build. Choose **Always Allow**.
- **Screen Recording**, only when you use *Capture Screen Area* to read a QR code.
- **Touch ID or password**, only if you turn the lock on.

## Uninstall

Delete `2FA-vlv.app`. Optionally remove `~/Library/Application Support/2FA-vlv/` and the Keychain item `dev.vlv.2fa-vlv` (Keychain Access app). Your codes are gone after that, so keep your recovery codes.
