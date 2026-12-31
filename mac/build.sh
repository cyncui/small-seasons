#!/bin/bash
set -eu
cd "$(dirname "$0")"
out="${BUILD_DIR:-$PWD/.build}"
if [[ ${1:-} = check ]]; then out="$out/check"; fi
src="${ART_DIR:-../paintings/dist/seasons}"
app="$out/Small Seasons.app/Contents"
mkdir -p "$app/MacOS" "$app/Resources" "$out/modules"
cp Info.plist "$app/"
for scene in cedar pond; do
  mkdir -p "$app/Resources/Art/$scene" "$app/Resources/Thumbnails/$scene"
  for ko in 11 19 29 39 52 54 59 66; do
    source="$src/$scene/$ko.png"
    dest="$app/Resources/Art/$scene/$ko.jpg"
    test -r "$source" || { echo "Missing $source" >&2; exit 1; }
    if [[ ! -s "$dest" || "$source" -nt "$dest" ]]; then
      sips -s format jpeg -s formatOptions 94 "$source" --out "$dest" >/dev/null
    fi
    thumb="$app/Resources/Thumbnails/$scene/$ko.png"
    if [[ ! -s "$thumb" || "$dest" -nt "$thumb" ]]; then
      sips -Z 120 -s format png "$dest" --out "$thumb" >/dev/null
    fi
  done
done
if [[ ! -f "$app/Resources/Seasons.icns" || Tools/Icon.swift -nt "$app/Resources/Seasons.icns" ]]; then
  swift -module-cache-path "$out/modules" Tools/Icon.swift "$out/Seasons.iconset" "$app/Resources/Art/pond/29.jpg"
  iconutil -c icns "$out/Seasons.iconset" -o "$app/Resources/Seasons.icns"
fi
flags=(-swift-version 5 -parse-as-library -target arm64-apple-macosx14.0 -module-cache-path "$out/modules" -O)
export PAINT_DIR="$app/MacOS"
export CARGO_TARGET_DIR="$out/target"
swiftc "${flags[@]}" -emit-library -Xlinker -install_name -Xlinker @rpath/libPainter.dylib \
  Engine.swift Calendar.swift Desktop.swift Wallpaper.swift Bridge.swift -o "$PAINT_DIR/libPainter.dylib"
cargo build --locked --release
cp "$CARGO_TARGET_DIR/release/small-seasons" "$PAINT_DIR/SmallSeasons"
codesign --force --sign - "$PAINT_DIR/libPainter.dylib"
codesign --force --sign - "$out/Small Seasons.app"
codesign --verify --strict --deep "$out/Small Seasons.app"
if [[ ${1:-} = check ]]; then
  cargo fmt --check
  cargo clippy --release --locked -- -D warnings
  swiftc "${flags[@]}" Desktop.swift Tests/Verify.swift -o "$out/verify"
  "$out/verify"
  swiftc "${flags[@]}" Engine.swift Calendar.swift Desktop.swift Wallpaper.swift Tests/Proof.swift -o "$out/proof"
  if [[ ! -e "$out/Art" ]]; then ln -s "Small Seasons.app/Contents/Resources/Art" "$out/Art"; fi
  swiftc "${flags[@]}" Engine.swift Calendar.swift Tests/Render.swift -o "$out/render"
  "$out/render"
  "$out/proof" "$out"
  mkdir -p "$out/frames"
  (cd "$out" && "./Small Seasons.app/Contents/MacOS/SmallSeasons" --check)
fi
