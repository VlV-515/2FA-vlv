# Blueprint: from Swift to Rust

Made with the `migrate-to-rust` skill.

## 1. Audit

Version 1.0.0 had 21 tests, all passing. Reading the code still showed 15 bugs, listed as fixed in the [release notes](../../.github/release-notes/v2.0.0.md). Three were reproduced in isolation: previous values applied by `@Published`, the instant with open permissions on each save, and names decoded twice. The rest come from reading the code.

## 2. Design

| Swift | Now |
| --- | --- |
| `TwoFACore` | `crates/core` |
| `AccountStore` | `accounts` (rules) and `vault` (files) |
| `AppDelegate` | `src-tauri/src/{lib,windows,menus}.rs` |
| `AppState`, `AppSettings` | `src-tauri/src/{model,commands,defaults}.rs` |
| `Services/*` | One file each in `src-tauri/src` |
| `UI/*` | `src/components` |
| `AppCopy` | `src/lib/texts.json` |

Tauri fits because the interface is a list and some forms, and it gives the same look as the other vlv apps. The cost is memory and size, see the [comparison](../benchmarks.md).

## 3. Same data

The bundle identifier, `vault.json`, the Keychain item and the preference keys do not change, so an update keeps everything.

`scripts/parity.sh 30000` gives the same random cases to both versions: 30,000 results equal, and the vaults that each version writes read the same in both (4,731 from Rust, 5,000 from Swift).

## 4. Exceptions to the skill

- **`unsafe`**: AppKit, Carbon, Core Image and LocalAuthentication need it. It is forbidden in `crates/core`, and each block in `src-tauri` states why it is sound.
- **SIMD, struct of arrays and PGO**: they do not apply. The app makes a few codes every 30 seconds.
