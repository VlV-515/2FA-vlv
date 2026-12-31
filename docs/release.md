# Release

Versions follow `MAJOR.MINOR.PATCH`. The version lives in `package.json` and `Cargo.toml`; `package-app.sh` stops if they differ.

1. Change both, and run `npm install --package-lock-only` and `cargo check`.
2. Write `.github/release-notes/vX.Y.Z.md`, and update the version and links in `README.md`.
3. Run `npm run check`, `npm test`, `cargo test --workspace`, clippy, and `./scripts/parity.sh`.
4. Run `./scripts/package-release.sh`. It also stops if the binary contains the home folder of the builder.
5. Open the packaged app with fictional data ([how](commands.md#test-without-touching-your-data)).
6. Run `./scripts/package-update.sh`. It asks for the password of the key.
7. Commit, tag `vX.Y.Z`, push, and create the GitHub release with the ZIP, its `.sha256`, the `.app.tar.gz` and `dist/latest.json`.
8. Upload the ZIP and its `.sha256` to [SourceForge](sourceforge.md).
9. Download the ZIP from both sites and check it.

## Key for updates

Create it once, outside the repository, with a password:

```sh
npx tauri signer generate -w ~/.tauri/2fa-vlv.key
```

Copy the content of `~/.tauri/2fa-vlv.key.pub` to `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`, and put the address of `latest.json` in the latest release in `plugins.updater.endpoints`. While either is empty, the app does not look for updates.

Keep a copy of the key and its password outside this Mac and never publish them. Without them no installed app can be updated.

## Signing

The Keychain ties its access to the signature. Create a local certificate once, so that updates keep it:

```sh
./scripts/local-certificate.sh
```

`package-app.sh` uses it when it exists and signs ad-hoc otherwise. Builds are not notarized.
