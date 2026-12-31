# 2FA-vlv agent guide

Private, open-source two-factor authenticator for macOS. Rust, Tauri 2 and Svelte 5.

- Use the local `caveman` skill in `ultra` mode for this project.
- Read `.claude/rules/*.md` before editing source. `.claude/skills/2fa-vlv-development/SKILL.md` has the workflow and the source map.
- Design system: `docs/design.md`. Human docs live in `docs/`; keep them in sync when behavior changes.

## Source map

- `crates/core`: codes, links, LastPass import, accounts, vault, settings. No macOS, no `unsafe`.
- `src-tauri`: windows, menus, Keychain, preferences, lock, clipboard, QR, shortcut, login item.
- `src`: interface in Svelte. Texts in `src/lib/texts.json`, tokens in `src/app.css`.
- `legacy/swift`: version 1.0.0. It must keep compiling; do not change it.

## Validation

- `npm run check` and `npm test`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all -- --check`
- `./scripts/parity.sh` when `crates/core` changes
- `./scripts/package-app.sh` when launch, windows, icon or release shape change

All commands: `docs/commands.md`.

## Git

- Small commits, one concern each: `feat:`, `fix:`, `docs:`, `chore:`, `build:`.
- Do not push, tag or publish unless asked. Version tags are `vX.Y.Z`. Current: `v2.0.1`.
- NEVER commit `data-example.json` (a real LastPass backup, gitignored). Never print its secrets.

## Constraints

- Every user-facing text exists in English and Spanish. The default is English.
- Every security or convenience feature stays optional.
- Secrets never in logs, preferences or git. Only the form of one account receives a secret in the interface.
- No analytics, iCloud or Electron. The only network code is the update check in `src-tauri/src/update.rs`; it sends nothing about the accounts.
- Keep the formats of `vault.json`, the Keychain item and the preferences: users update from 1.0.0.
- Test with `TWOFA_DATA_DIR` and `scripts/fake-vault.py`, never with the real vault. Open the app only if the user agrees.
