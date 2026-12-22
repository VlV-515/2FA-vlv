# macOS rules

- Rust owns the state. Windows are web views that exist only while open; never keep one hidden.
- Respect light and dark appearance: use the tokens of `src/app.css`, never raw colors in components.
- Lucide icons. Letter badges for services. No emoji as icons (flags in the language picker are the one exception).
- Each icon-only button needs `title` and `aria-label`. Do not rely on color alone (the ring shows seconds as a number).
- Codes use the monospaced font to avoid layout jumps.
- Clipboard writes go through `clipboard.rs` (concealed type and cleared later).
- Keychain: one generic-password item with every secret. If it fails, keep the secrets in the vault file and show a warning.
- Every `unsafe` block states why it is sound. AppKit calls run on the main thread.
- Never emit an event while the lock of `Model` is held.
- Ad-hoc signing means Keychain and login-item prompts can come back after updates. Document, do not hack around.
