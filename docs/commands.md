# Commands

| Command | What it does |
| --- | --- |
| `npm ci` | Installs the interface tools. |
| `npm run dev` | The interface in a browser at `127.0.0.1:1431`, with fictional data. |
| `npm run tauri dev` | The app, with live reload. |
| `npm run check` / `npm test` | Checks types / tests the interface rules. |
| `cargo test --workspace` | Tests the Rust code. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Lints it. |
| `./scripts/parity.sh [cases]` | Compares the rules with the Swift version. Needs Swift. |
| `./scripts/package-app.sh` | Builds and signs `dist/2FA-vlv.app`. |
| `./scripts/package-release.sh` | The same, plus the ZIP and its `.sha256`. |
| `./scripts/local-certificate.sh` | Creates the certificate that signs the app on this Mac, once. |
| `./scripts/package-update.sh` | Signs the update package and writes `latest.json`. |
| `./scripts/prepare-sourceforge-release.sh` | Collects the files for SourceForge. |
| `./scripts/publish-sourceforge.sh` | Uploads them with SSH. |
| `./scripts/generate-app-icon.py` | Renders the icons from `Support/*.svg`. |
| `./scripts/fake-vault.py FOLDER [ACCOUNTS]` | Writes a vault with fictional accounts. |

## Test without touching your data

```bash
./scripts/fake-vault.py /tmp/2fa-test
```

```bash
TWOFA_DATA_DIR=/tmp/2fa-test dist/2FA-vlv.app/Contents/MacOS/2FA-vlv
```

With `TWOFA_DATA_DIR`, the vault, the Keychain item and the preferences (`dev.vlv.2fa-vlv.test`) are all separate.
