# SourceForge Mirror

SourceForge is a secondary mirror for 2FA-vlv release files. GitHub Releases remain the primary source.

- Public project: <https://sourceforge.net/projects/vlv-2fa/>
- Release folder after upload: <https://sourceforge.net/projects/vlv-2fa/files/v2.1.1/>
- Username: `vlv`

The name of the project there is `vlv-2fa`, not the one of the repository.

## Prepare local files

```sh
./scripts/prepare-sourceforge-release.sh
```

Creates (the `dist/` folder is gitignored):

```text
dist/sourceforge/v2.1.1/2FA-vlv-2.1.1-macos-arm64-unsigned.zip
dist/sourceforge/v2.1.1/2FA-vlv-2.1.1-macos-arm64-unsigned.zip.sha256
dist/sourceforge/v2.1.1/README-v2.1.1.md
```

`README-v2.1.1.md` appears as release notes in the SourceForge file browser.

## Upload with the web UI

1. Open the project, go to Files, add folder `v2.1.1`.
2. Upload the three files above.
3. Mark the ZIP as the default macOS download if asked.

## Upload with SSH

```sh
./scripts/publish-sourceforge.sh
```

Uploads to `/home/frs/project/vlv-2fa/v2.1.1/`. Direct download:

```text
https://sourceforge.net/projects/vlv-2fa/files/v2.1.1/2FA-vlv-2.1.1-macos-arm64-unsigned.zip/download
```

## SSH key setup

```sh
ssh-keygen -t ed25519 -C "vlv for sourceforge" -f ~/.ssh/id_ed25519_sourceforge
cat ~/.ssh/id_ed25519_sourceforge.pub
```

Add the public key in the SourceForge account settings, then verify:

```sh
ssh vlv@frs.sourceforge.net true
```

The ED25519 fingerprint of `frs.sourceforge.net` is `SHA256:209BDmH3jsRyO9UeGPPgLWPSegKmYCBIya0nR/AWWCY`.

## Signing status

Builds have no Apple Developer ID and are not notarized. SourceForge does not change Gatekeeper behavior.
