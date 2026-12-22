#!/usr/bin/env bash
# Gives the same random cases to the Swift version and to this one, and compares the results.
# Usage: scripts/parity.sh [cases]
set -euo pipefail

CASES="${1:-30000}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OLD="$ROOT_DIR/legacy/swift/Sources"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mkdir "$WORK/vaults"

cd "$ROOT_DIR"
cargo build -q --release -p twofa-core --example parity &
RUST_BUILD=$!
SWIFT="$ROOT_DIR/target/parity-swift"
if [[ ! -x "$SWIFT" || crates/core/parity/main.swift -nt "$SWIFT" ]]; then
  # One module, so the sources need no `import TwoFACore`.
  sed '/^import TwoFACore$/d' "$OLD/TwoFAvlv/UI/Theme.swift" > "$WORK/Theme.swift"
  swiftc -O -o "$SWIFT" "$OLD"/TwoFACore/*.swift "$WORK/Theme.swift" crates/core/parity/main.swift
fi
wait "$RUST_BUILD"
RUST="target/release/examples/parity"

"$RUST" inputs "$CASES" > "$WORK/inputs"
"$RUST" run "$WORK/vaults" < "$WORK/inputs" > "$WORK/rust.txt" &
"$SWIFT" run "$WORK/vaults" < "$WORK/inputs" > "$WORK/swift.txt"
wait

compare() {
  if cmp -s "$2" "$3"; then
    echo "$1: $(wc -l < "$2" | tr -d ' ') equal"
  else
    echo "$1: DIFFERENT" >&2
    diff "$2" "$3" | head -20 >&2
    exit 1
  fi
}
compare "Results" "$WORK/swift.txt" "$WORK/rust.txt"
for author in rust swift; do
  "$RUST" read "$WORK/vaults" "$author" > "$WORK/a.txt"
  "$SWIFT" read "$WORK/vaults" "$author" > "$WORK/b.txt"
  compare "Vaults written by $author" "$WORK/b.txt" "$WORK/a.txt"
done
