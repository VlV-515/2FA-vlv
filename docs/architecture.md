# Architecture

```
src (Svelte)  --commands-->  src-tauri (macOS)  -->  crates/core (rules)
              <--"state"---
```

Rust is the only owner of the data. A window asks for a change with a command; the change is saved, and every open window receives the new state and asks for the list again.

## `crates/core`

Rules without macOS, with `#![forbid(unsafe_code)]`.

| Module | Contents |
| --- | --- |
| `otp`, `base32` | TOTP, HOTP and Steam codes (RFC 4226 and 6238) |
| `uri`, `lastpass` | `otpauth://` links and LastPass backups |
| `accounts` | Accounts, folders, order, sections and search |
| `vault` | `vault.json` plus the secrets, and what to do when either fails |
| `settings`, `brand`, `text` | Preferences, badge colors, and the texts shared with the interface |

## `src-tauri`

| File | Contents |
| --- | --- |
| `model.rs` | Shared state behind one mutex, and the test folder `TWOFA_DATA_DIR` |
| `commands.rs` | Everything the interface can ask for |
| `windows.rs`, `menus.rs` | Main window, settings, menu bar list, menus |
| `lock.rs` | Touch ID or password, inactivity, sleep |
| `update.rs` | Looks for, verifies and installs new versions. The only network code |
| `keychain.rs`, `defaults.rs` | Secrets and preferences, in the format of version 1.0.0 |
| `clipboard.rs`, `qr.rs`, `hotkey.rs`, `login_item.rs`, `links.rs` | One macOS service each |

Each window is a web view that exists only while it is open. The app keeps running without windows.

## `src`

`lib/app.svelte.ts` holds the state of a window and its actions, `lib/logic.ts` the rules without a screen, and `lib/demo.ts` fictional data for `npm run dev`. `app.css` has the Ayu tokens. All texts are in `lib/texts.json`, in English and Spanish.

## What the interface receives

- Lists never carry secrets. The form of one account does, on request.
- With *Hide codes* on, a code is sent only after its click.
- While the app is locked, lists and codes are empty and changes are refused.

## Compatibility

`scripts/parity.sh` compiles the Swift sources of `legacy/swift` and compares them with the Rust rules over random cases: codes, links, backups, badge colors, edits, and vaults written by each version and read by the other.
