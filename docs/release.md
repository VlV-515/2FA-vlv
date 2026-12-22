# Release

Versions follow `MAJOR.MINOR.PATCH`. The version lives in `package.json` and `Cargo.toml`; `package-app.sh` stops if they differ.

1. Change both, and run `npm install --package-lock-only` and `cargo check`.
2. Write `.github/release-notes/vX.Y.Z.md`, and update the version and links in `README.md`.
3. Run `npm run check`, `npm test`, `cargo test --workspace`, clippy, and `./scripts/parity.sh`.
4. Run `./scripts/package-release.sh`. It also stops if the binary contains the home folder of the builder.
5. Open the packaged app with fictional data ([how](commands.md#test-without-touching-your-data)).
6. Commit, tag `vX.Y.Z`, push, and create the GitHub release with the ZIP and its `.sha256`.
7. Upload the same files to [SourceForge](sourceforge.md).
8. Download the ZIP from both sites and check it.

Builds are ad-hoc signed and not notarized.
