# Project rules

- Product: simple, open-source, authenticator (online only to update itself) for macOS. Prefer fewer features done well.
- Keep the logic in `crates/core` (testable, no macOS). Commands and components stay thin.
- New text: add it to `src/lib/texts.json` in English and Spanish. Rust and Svelte read the same file.
- New optional behavior: add it to `Settings` in `crates/core`, default to the safest option, expose it in Settings.
- Add a test for every change in `crates/core`. OTP changes must keep the RFC vectors passing.
- Never log or print secrets, codes, or the contents of backup files.
- Keep `data-example.json` out of git and out of fixtures; tests use synthetic data.
- Update `docs/` and the README when behavior, settings or commands change.
- The version lives in `package.json` and `Cargo.toml`. Change both.
