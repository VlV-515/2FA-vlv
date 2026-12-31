#!/usr/bin/env bash
set -euo pipefail

ARCHIVE_NAME_PREFIX="2FA-vlv"
APP_DISPLAY_NAME="2FA-vlv"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="$ROOT_DIR/dist"
VERSION="$(node -p "require('$ROOT_DIR/package.json').version")"
ARCH="$(uname -m)"
ARCHIVE_NAME="$ARCHIVE_NAME_PREFIX-$VERSION-macos-$ARCH-unsigned.zip"
ARCHIVE_PATH="$DIST_DIR/$ARCHIVE_NAME"

# A wrong address is built into the app, and that copy can never update itself.
REPOSITORY="$(git -C "$ROOT_DIR" remote get-url origin | sed -E 's#^git@github.com:#https://github.com/#; s#\.git$##')"
ENDPOINT="$(node -p "require('$ROOT_DIR/src-tauri/tauri.conf.json').plugins.updater.endpoints[0]")"
if [[ "$ENDPOINT" != "$REPOSITORY/releases/latest/download/latest.json" ]]; then
  echo "The update address in tauri.conf.json does not match the repository of origin." >&2
  exit 1
fi

"$ROOT_DIR/scripts/package-app.sh"

rm -f "$ARCHIVE_PATH" "$ARCHIVE_PATH.sha256"
(
  cd "$DIST_DIR"
  /usr/bin/ditto -c -k --sequesterRsrc --keepParent "$APP_DISPLAY_NAME.app" "$ARCHIVE_NAME"
  shasum -a 256 "$ARCHIVE_NAME" > "$ARCHIVE_NAME.sha256"
)

echo "Created $ARCHIVE_PATH"
echo "Created $ARCHIVE_PATH.sha256"
echo "Release build: no Developer ID. Not notarized."
