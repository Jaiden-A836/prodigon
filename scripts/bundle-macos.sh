#!/bin/sh
# Builds Prodigon.app with its icon.
# Usage: scripts/bundle-macos.sh  (writes target/Prodigon.app)
set -eu
cd "$(dirname "$0")/.."
cargo build --release
app=target/Prodigon.app
set_dir=target/prodigon.iconset
rm -rf "$app" "$set_dir"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$set_dir"
for size in 16 32 128 256 512; do
    double=$((size * 2))
    sips -z $size $size crates/prodigon/assets/icon.png --out "$set_dir/icon_${size}x${size}.png" >/dev/null
    sips -z $double $double crates/prodigon/assets/icon.png --out "$set_dir/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$set_dir" -o "$app/Contents/Resources/Prodigon.icns"
cp target/release/prodigon "$app/Contents/MacOS/Prodigon"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Prodigon</string>
<key>CFBundleIconFile</key><string>Prodigon</string>
<key>CFBundleIdentifier</key><string>games.prodigon</string>
<key>CFBundleName</key><string>Prodigon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
rm -rf "$set_dir"
echo "$app"
