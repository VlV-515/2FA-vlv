---
name: 2fa-vlv-development
description: Develop, test, package and document the 2FA-vlv macOS authenticator (Rust, Tauri 2, Svelte 5). Use for any implementation task in this repo.
---

# 2FA-vlv development

## Workflow

1. Read `AGENTS.md`, `.claude/rules/*.md` and `references/source-map.md`.
2. Rule change? Edit `crates/core` and add a test in `crates/core/tests`. Run `./scripts/parity.sh`.
3. Interface change? Edit `src/components`; add texts to `src/lib/texts.json`; use the tokens of `src/app.css`. Review it with `npm run dev`.
4. New option? Add it to `Settings` in `crates/core` and `src/lib/types.ts`, react to it in `set_setting`, and show it in `Settings.svelte`.
5. New command? Add it to `commands.rs`, `generate_handler!` in `lib.rs`, `app.svelte.ts` and `demo.ts`. Refuse it while the app is locked if it touches accounts.
6. Run the validation of `AGENTS.md`, update `docs/`, and commit.

## Gotchas

- `vault.json` has no secrets while the Keychain is used; `Vault` joins them when it opens.
- HOTP codes do not advance on copy; the button of the row calls `next_code`.
- Steam codes: SHA-1, 5 characters from their own alphabet, period 30.
- LastPass folders 0 and 1 are built in ("Otras cuentas", "Favoritos"), not real folders.
- The vault writes identifiers in capitals; the interface receives them in lowercase.
- WebKit does not paint a covered window, so a screenshot of one is blank.
