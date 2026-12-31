#!/usr/bin/env bash
# Builds a release version and leaves it signed in "dist/2FA-vlv.app".
set -euo pipefail

APP_BUNDLE_NAME="2FA-vlv"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILT_APP="$ROOT_DIR/target/release/bundle/macos/$APP_BUNDLE_NAME.app"
APP_DIR="$ROOT_DIR/dist/$APP_BUNDLE_NAME.app"

# rustup installs here; a shell opened before the install does not have it in PATH.
if ! command -v cargo >/dev/null && [[ -f "$HOME/.cargo/env" ]]; then
  source "$HOME/.cargo/env"
fi
if ! command -v cargo >/dev/null; then
  echo "Rust is missing. Install it with rustup." >&2
  exit 1
fi

# From scripts/local-certificate.sh, if it was used on this Mac.
LOCAL_IDENTITY="$(security find-identity -p codesigning | awk '/"2FA-vlv local"/ { print $2; exit }')"

cd "$ROOT_DIR"
VERSION="$(node -p "require('./package.json').version")"
CARGO_VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)"
if [[ "$VERSION" != "$CARGO_VERSION" ]]; then
  echo "Versions differ: package.json has $VERSION, Cargo.toml has $CARGO_VERSION" >&2
  exit 1
fi

[[ -d node_modules ]] || npm ci

# Panic messages carry source paths. Keep the home folder of the builder out of the binary.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$ROOT_DIR=/source --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"

# Signing happens below, once, on the final copy.
env -u APPLE_SIGNING_IDENTITY npm run tauri build -- --bundles app

if grep -qaF "$HOME/" "$BUILT_APP/Contents/MacOS/"*; then
  echo "The binary contains paths from $HOME" >&2
  exit 1
fi

mkdir -p "$ROOT_DIR/dist"
rm -rf "$APP_DIR"
ditto "$BUILT_APP" "$APP_DIR"
if [[ -n "$LOCAL_IDENTITY" ]]; then
  codesign --force --deep --timestamp=none --sign "$LOCAL_IDENTITY" "$APP_DIR"
  SIGNATURE="local certificate"
else
  codesign --force --deep --sign - "$APP_DIR"
  SIGNATURE="ad-hoc only"
fi
codesign --verify --deep --strict "$APP_DIR"

echo "Packaged $APP_DIR"
echo "Version $VERSION"
echo "Signature: $SIGNATURE. No Developer ID. Not notarized."
