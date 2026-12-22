#!/usr/bin/env bash
set -euo pipefail

APP_NAME="2FA-vlv"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="$ROOT_DIR/dist"
VERSION="$(node -p "require('$ROOT_DIR/package.json').version")"
SOURCEFORGE_DIR="$DIST_DIR/sourceforge/v$VERSION"
ARCHIVE_NAME="$APP_NAME-$VERSION-macos-$(uname -m)-unsigned.zip"

if [[ ! -f "$DIST_DIR/$ARCHIVE_NAME" || ! -f "$DIST_DIR/$ARCHIVE_NAME.sha256" ]]; then
  "$ROOT_DIR/scripts/package-release.sh"
fi

rm -rf "$SOURCEFORGE_DIR"
mkdir -p "$SOURCEFORGE_DIR"
cp "$DIST_DIR/$ARCHIVE_NAME" "$SOURCEFORGE_DIR/$ARCHIVE_NAME"
cp "$DIST_DIR/$ARCHIVE_NAME.sha256" "$SOURCEFORGE_DIR/$ARCHIVE_NAME.sha256"
cp "$ROOT_DIR/.github/release-notes/v$VERSION.md" "$SOURCEFORGE_DIR/README-v$VERSION.md"

echo "Prepared $SOURCEFORGE_DIR"
echo "Create a SourceForge project before uploading these exact release files."
