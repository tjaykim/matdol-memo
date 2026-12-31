#!/bin/sh
# Build the installers (after the cargo builds): sh installer/build-installers.sh <output folder>
# LINUX_BIN and WINDOWS_BIN can point to programs built elsewhere.
# Requires: makensis (NSIS 3), tar, gzip
set -e
ROOT=$(cd "$(dirname "$0")/.." && pwd)
OUT=${1:-$ROOT/dist}
VER=$(grep -m1 '^version' "$ROOT/Cargo.toml" | cut -d'"' -f2)
mkdir -p "$OUT"
OUT=$(cd "$OUT" && pwd)
WINDOWS_BIN=${WINDOWS_BIN:-$ROOT/target/x86_64-pc-windows-gnu/release/matdol-memo.exe}
LINUX_BIN=${LINUX_BIN:-$ROOT/target/release/matdol-memo}
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# Windows (x86_64-pc-windows-gnu build)
mkdir "$TMP/win"
cp "$WINDOWS_BIN" "$ROOT/README.md" "$ROOT/LICENSE" "$ROOT/THIRD-PARTY-LICENSES.txt" "$ROOT/NOTICE.md" "$TMP/win/"
(cd "$ROOT/installer/windows" && makensis -V2 -DVERSION="$VER" -DSRCDIR="$TMP/win" -DOUTFILE="$OUT/matdol-memo-$VER-windows-setup.exe" matdol-memo.nsi)

# Linux (self-extracting shell script)
mkdir "$TMP/lin"
cp "$LINUX_BIN" "$ROOT/README.md" "$ROOT/LICENSE" "$ROOT/THIRD-PARTY-LICENSES.txt" "$ROOT/NOTICE.md" "$ROOT/assets/icon256.png" "$TMP/lin/"
(cd "$TMP/lin" && tar --owner=0 --group=0 --numeric-owner -czf "$TMP/payload.tar.gz" .)
sed "s/@VERSION@/$VER/" "$ROOT/installer/linux/install-header.sh" > "$OUT/matdol-memo-$VER-linux-install.sh"
cat "$TMP/payload.tar.gz" >> "$OUT/matdol-memo-$VER-linux-install.sh"
chmod +x "$OUT/matdol-memo-$VER-linux-install.sh"
ls -la "$OUT"
