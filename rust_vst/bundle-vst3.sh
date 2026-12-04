#!/bin/sh
set -eu

if [ "$(uname -s)" != Darwin ]; then
    echo "This bundling script needs macOS." >&2
    exit 1
fi

cd "$(dirname "$0")"
cargo build --release --locked --lib --target-dir target

bundle=target/bundled/RustVstSynth.vst3
mkdir -p "$bundle/Contents/MacOS"
cp target/release/librust_vst.dylib "$bundle/Contents/MacOS/RustVstSynth"
cat > "$bundle/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key>
    <string>RustVstSynth</string>
    <key>CFBundleIdentifier</key>
    <string>com.alanthewizard.rust-vst-synth</string>
    <key>CFBundleName</key>
    <string>Rust VST Synth</string>
    <key>CFBundlePackageType</key>
    <string>BNDL</string>
    <key>CFBundleVersion</key>
    <string>1</string>
</dict>
</plist>
PLIST

codesign --force --sign - "$bundle"
printf 'Built %s\n' "$bundle"
