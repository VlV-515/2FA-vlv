# Security

## Where data lives

| Data | Location |
| --- | --- |
| Account list, folders, order | `~/Library/Application Support/2FA-vlv/vault.json` (mode 0600) |
| Secret keys (default) | One macOS Keychain item: service `dev.vlv.2fa-vlv`, account `secrets`, this-device-only |
| Secret keys (Keychain off) | Inline in `vault.json` |
| Preferences | `UserDefaults` (no secrets) |

If Keychain writes fail, the app saves secrets in the vault file instead (so nothing is lost) and shows a warning.

## What the app does

- No analytics. No accounts.
- The only network use is the update check: it asks GitHub for `latest.json` at launch and every six hours, and downloads a new version only when you click. Nothing about your accounts is sent. Turn it off in Settings → About; *Check now* still works.
- An update is installed only if it is signed with the key of the developer, for the version it claims to be.
- Copied codes use the concealed pasteboard type, so well-behaved clipboard managers skip them, and are cleared after a delay.
- Optional lock uses `LocalAuthentication` (Touch ID, Watch, or login password).
- If the vault or the Keychain cannot be read, the app says so and writes nothing until it can.
- Optional hidden codes protect against shoulder surfing.

## What it does not do

- It is not a password manager and does not encrypt `vault.json` when Keychain is off. Anyone with your user account and file access can read secrets in that mode.
- No encrypted export or cloud backup yet. Losing the Mac means losing the codes. Keep recovery codes.
- Releases are signed with a local certificate, not with an Apple Developer ID, and are not notarized.
- The LastPass backup you import contains plain secrets. Delete it after importing, or store it somewhere encrypted. This repo gitignores `data-example.json`.

## Reporting issues

Open an issue at <https://github.com/VlV-515/2fa-vlv/issues>. Do not paste real secrets or backups.
