# Source map

| Path | Role |
| --- | --- |
| `crates/core/src/{otp,base32,uri,lastpass}.rs` | Codes, keys, links, LastPass backups |
| `crates/core/src/{model,accounts,vault}.rs` | Accounts and folders, their order, `vault.json` plus secrets |
| `crates/core/src/{settings,brand,text}.rs` | Preferences, badge colors, texts |
| `crates/core/parity`, `examples` | Comparison with Swift, and the benchmark |
| `src-tauri/src/{lib,model,commands}.rs` | Start, shared state, commands |
| `src-tauri/src/{windows,menus}.rs` | Windows, menu bar list, menus |
| `src-tauri/src/{lock,keychain,defaults,clipboard,qr,hotkey,login_item,links}.rs` | One macOS service each |
| `src/lib/*.ts` | State, actions, rules without a screen, demo data |
| `src/components/*.svelte` | Views |
| `scripts/*` | Packaging, icons, parity, fictional data |
