#!/usr/bin/env bash
# Renders the app icon (assets/app-icon/labcanvas.svg) to Android launcher icons in
# android/target/android-res/mipmap-*/ic_launcher.png, the resources folder android/Cargo.toml
# names. Run before `cargo apk build`. Needs the `resvg` command line tool
# (`cargo install resvg --locked`).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
res="$root/android/target/android-res"

for density_size in mdpi:48 hdpi:72 xhdpi:96 xxhdpi:144 xxxhdpi:192; do
  density="${density_size%%:*}"
  size="${density_size##*:}"
  mkdir -p "$res/mipmap-$density"
  resvg -w "$size" -h "$size" "$root/assets/app-icon/labcanvas.svg" "$res/mipmap-$density/ic_launcher.png"
done

echo "rendered launcher icons in $res"
