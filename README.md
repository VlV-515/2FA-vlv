<div align="center">

<img src="Support/AppIcon.png" width="148" alt="2FA-vlv icon: an amber hardware token. Its screen shows the digits of a code and its bar the time left">

# 2FA-vlv

**Your two-factor codes, one click away.**

A small authenticator for the Mac.<br>
Free and open source.

[**Download v2.1.0**](https://github.com/VlV-515/2FA-vlv/releases/tag/v2.1.0) · [Install](#install) · [Usage](docs/usage.md) · [What's new](.github/release-notes/v2.1.0.md) · [Español](docs/README.es.md)

<img alt="Version 2.1.0" src="https://img.shields.io/badge/version-2.1.0-E6B450?style=flat-square&labelColor=0B0E14">
<img alt="macOS 13 or newer" src="https://img.shields.io/badge/macOS-13%2B-73B8FF?style=flat-square&logo=apple&logoColor=white&labelColor=0B0E14">
<img alt="Built with Rust and Tauri 2" src="https://img.shields.io/badge/Rust-Tauri%202-F26D78?style=flat-square&logo=rust&logoColor=white&labelColor=0B0E14">
<img alt="MIT license" src="https://img.shields.io/badge/license-MIT-7FD962?style=flat-square&labelColor=0B0E14">

<img src="docs/assets/readme/main.png" width="820" alt="The list of accounts in the dark and the light theme, with codes and countdown rings">

<sub>Fictional accounts.</sub>

</div>

## Features

- **Click a code to copy it.** It leaves the clipboard after 30 seconds, and clipboard managers that respect concealed items skip it.
- **Always at hand.** Open the list from the menu bar, or show the window with `⌃⌥⌘2` if you turn the shortcut on.
- **Easy to fill.** Import a LastPass Authenticator backup, paste an `otpauth://` link, read a QR code from an image or the screen, or type the key.
- **Every common type.** Time-based (TOTP), counter-based (HOTP) and Steam Guard; SHA-1, SHA-256 and SHA-512; 4 to 10 digits.
- **In your order.** Favorites, folders, search, and drag to reorder.
- **Locked if you want.** Touch ID or your password, after some minutes without use or when the Mac sleeps.
- **Dark, light, or system theme**, with the Ayu palette. English and Spanish.
- **Up to date.** It looks for new versions and installs them when you click. You can turn that off.
- **Private.** No account, analytics, or cloud. The keys stay in the Keychain of your Mac.

<p align="center">
  <img src="docs/assets/readme/settings-dark.png" width="59%" alt="General settings in the dark theme">
  <img src="docs/assets/readme/add-light.png" width="35%" alt="The form to add an account, in the light theme">
</p>

## Install

1. Download `2FA-vlv-2.1.0-macos-arm64-unsigned.zip` and its `.sha256` file from the [2.1.0 release](https://github.com/VlV-515/2FA-vlv/releases/tag/v2.1.0). [SourceForge](https://sourceforge.net/projects/vlv-2fa/) is the mirror.
2. Optional but recommended: check the download from the folder that contains both files.

   ```bash
   shasum -a 256 -c 2FA-vlv-2.1.0-macos-arm64-unsigned.zip.sha256
   ```

3. Unzip it and move `2FA-vlv.app` to `/Applications`.
4. On the first launch, Control-click the app and choose **Open** if Gatekeeper asks.

It needs macOS 13 or newer and a Mac with Apple silicon. On an Intel Mac, [build it from source](docs/installation.md#build-from-source). If you come from version 1.0.0, your accounts and settings stay.

> **Signing status:** v2.1.0 has no Apple Developer ID and is not notarized, so Gatekeeper may warn on the first launch.

> **Keep your recovery codes.** There is no cloud and no export yet: if you lose the Mac, you lose the codes.

## Performance

With codes on screen, this version uses about a third of the CPU of the Swift one. It is also larger and needs more memory, because the interface is a web view. [See the full comparison](docs/benchmarks.md).

## Development

```bash
npm ci
npm run check && npm test
cargo test --workspace
./scripts/package-app.sh
```

| Folder | Contents |
| --- | --- |
| `crates/core` | Codes, links, import, accounts and vault, without `unsafe` |
| `src-tauri` | macOS: windows, menus, Keychain, lock, clipboard, QR codes |
| `src` | Interface, in Svelte |
| `Support` | Icon sources |
| `docs` | [Usage, settings, security, architecture, releases](docs/README.md) |
| `legacy/swift` | The Swift version, 1.0.0 |

## License

[MIT](LICENSE). Part of a family of small Mac tools, with [Paste vlv](https://github.com/VlV-515/paste-vlv) and [Screen size vlv](https://github.com/VlV-515/screen-size-vlv).
