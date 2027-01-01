#!/usr/bin/env bash
# Prepares the files the desktop packages need, before `cargo packager --release`:
#   - the app icon (assets/app-icon/labcanvas.svg) rendered to PNG sizes, in target/app-icon/;
#   - the licence of the Inter typeface the release build embeds, in target/package-extras/.
# Needs the `resvg` command line tool (`cargo install resvg --locked`) and CRAFT_FONTS_DIR, the
# storytold/craft-fonts checkout the build embeds Inter from (see README).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

icons="$root/target/app-icon"
mkdir -p "$icons"
for size in 32 64 128 256 512 1024; do
  resvg -w "$size" -h "$size" "$root/assets/app-icon/labcanvas.svg" "$icons/labcanvas-$size.png"
done

if [[ -z "${CRAFT_FONTS_DIR:-}" || ! -f "$CRAFT_FONTS_DIR/fonts/inter/OFL.txt" ]]; then
  echo "error: set CRAFT_FONTS_DIR to a storytold/craft-fonts checkout; packages embed its Inter" >&2
  exit 1
fi
extras="$root/target/package-extras"
mkdir -p "$extras"
cp "$CRAFT_FONTS_DIR/fonts/inter/OFL.txt" "$extras/OFL-inter.txt"

echo "prepared $icons and $extras"
