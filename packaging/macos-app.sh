#!/bin/sh
# Builds the launcher as a universal Mac app and zips it. usage: macos-app.sh OUT.zip
set -eu
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=11.0
version=$(sed -n 's/^version = "\(.*\)"/\1/p' apps/launcher/Cargo.toml | head -1)
for t in x86_64 aarch64; do cargo build --release --locked -p supernova-synths --target $t-apple-darwin; done
app="target/app/Supernova Synths.app/Contents"
rm -rf target/app
mkdir -p "$app/MacOS" "$app/Resources"
lipo -create -output "$app/MacOS/supernova-synths" \
  target/x86_64-apple-darwin/release/supernova-synths target/aarch64-apple-darwin/release/supernova-synths
cp apps/launcher/assets/icon.icns "$app/Resources/icon.icns"
cat > "$app/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Supernova Synths</string>
<key>CFBundleIdentifier</key><string>io.github.paolosupernova.launcher</string>
<key>CFBundleExecutable</key><string>supernova-synths</string>
<key>CFBundleIconFile</key><string>icon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
P
codesign --force --sign - "target/app/Supernova Synths.app"
ditto -c -k --keepParent "target/app/Supernova Synths.app" "$1"
