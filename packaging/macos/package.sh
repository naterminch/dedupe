#!/usr/bin/env bash
# Build the macOS release assets: a signed/notarized dedupe.app when the
# Developer ID and App Store Connect API key secrets are present (ad-hoc
# otherwise), a DMG installer, and the tar.gz used by in-app updates.
set -euo pipefail

tag="${1:?release tag, e.g. v0.1.4}"
target="${2:?rust target, e.g. aarch64-apple-darwin}"
platform="${3:?updater platform, e.g. macos-aarch64}"

version="${tag#v}"
script_dir="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$script_dir/../.." && pwd)"
cd "$root"

binary="${DEDUPE_BINARY:-target/$target/release/dedupe}"
name="dedupe-$tag-$platform"
app="staging/dedupe.app"
dmg="dist/$name.dmg"
tarball="dist/$name.tar.gz"

work="$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/dedupe-package.XXXXXX")"
keychain=""
identity=""
api_key="$work/api_key.p8"

cleanup() {
    if [ -n "$keychain" ]; then
        security delete-keychain "$keychain" 2>/dev/null || true
    fi
    rm -rf "$work"
}
trap cleanup EXIT

if [ ! -f "$binary" ]; then
    echo "error: built binary not found at $binary" >&2
    exit 1
fi

rm -rf "$app" staging/dmgroot
mkdir -p dist "$app/Contents/MacOS" "$app/Contents/Resources/nsh/assets"
cp "$binary" "$app/Contents/MacOS/dedupe"
chmod 755 "$app/Contents/MacOS/dedupe"
cp assets/updater.json "$app/Contents/Resources/nsh/assets/nsh-updater.json"
write_app_json_config() {
    printf '{"id":"com.naterminch.dedupe","name":"dedupe","version":"%s"}\n' "$version" \
        > "$app/Contents/Resources/nsh/app.json"
}
write_app_json_config

# Finder/Dock icon, built from the same logo the GUI shows.
iconset="$work/dedupe.iconset"
mkdir -p "$iconset"
for s in 16 32 128 256 512; do
    sips -z "$s" "$s" assets/icons/logo.png --out "$iconset/icon_${s}x${s}.png" > /dev/null
    d=$((s * 2))
    if [ "$d" -le 1024 ]; then
        sips -z "$d" "$d" assets/icons/logo.png --out "$iconset/icon_${s}x${s}@2x.png" > /dev/null
    fi
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/dedupe.icns"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>dedupe</string>
  <key>CFBundleDisplayName</key>
  <string>dedupe</string>
  <key>CFBundleIdentifier</key>
  <string>com.naterminch.dedupe</string>
  <key>CFBundleExecutable</key>
  <string>dedupe</string>
  <key>CFBundleIconFile</key>
  <string>dedupe</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${version}</string>
  <key>CFBundleVersion</key>
  <string>${version}</string>
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
PLIST

sign_app=0
if [ -n "${MACOS_CERTIFICATE_P12:-}" ]; then
    if [ -z "${APPLE_API_KEY_P8:-}" ] || [ -z "${APPLE_API_KEY_ID:-}" ] || [ -z "${APPLE_API_ISSUER_ID:-}" ]; then
        echo "error: MACOS_CERTIFICATE_P12 is set but APPLE_API_KEY_P8, APPLE_API_KEY_ID or APPLE_API_ISSUER_ID is missing" >&2
        exit 1
    fi
    keychain="$work/signing.keychain-db"
    kc_pass="$(uuidgen)"
    echo "$MACOS_CERTIFICATE_P12" | base64 --decode > "$work/cert.p12"
    security create-keychain -p "$kc_pass" "$keychain"
    security set-keychain-settings -lut 21600 "$keychain"
    security unlock-keychain -p "$kc_pass" "$keychain"
    security import "$work/cert.p12" -k "$keychain" \
        -P "${MACOS_CERTIFICATE_PASSWORD:-}" -T /usr/bin/codesign
    rm -f "$work/cert.p12"
    security set-key-partition-list -S apple-tool:,apple: -s -k "$kc_pass" "$keychain" > /dev/null
    security list-keychains -d user -s "$keychain" $(security list-keychains -d user | tr -d '"')
    identity="$(security find-identity -v -p codesigning "$keychain" \
        | grep -o '"Developer ID Application: [^"]*"' | head -1 | tr -d '"')"
    if [ -z "$identity" ]; then
        echo "error: no Developer ID Application identity in MACOS_CERTIFICATE_P12" >&2
        exit 1
    fi
    echo "Signing as $identity"
    codesign --force --options runtime --timestamp \
        --sign "$identity" --keychain "$keychain" "$app"
    codesign --verify --deep --strict --verbose=2 "$app"

    echo "$APPLE_API_KEY_P8" | base64 --decode > "$api_key"
    notarize() {
        xcrun notarytool submit "$1" \
            --key "$api_key" \
            --key-id "$APPLE_API_KEY_ID" \
            --issuer "$APPLE_API_ISSUER_ID" \
            --wait --timeout 30m
    }
    ditto -c -k --keepParent "$app" "$work/dedupe-notarize.zip"
    notarize "$work/dedupe-notarize.zip"
    xcrun stapler staple "$app"
    xcrun stapler validate "$app"
    spctl --assess --type execute --verbose=2 "$app"
    sign_app=1
else
    echo "::warning::No Developer ID secrets set: the macOS app is ad-hoc signed and not notarized"
    codesign --force --deep --sign - "$app"
    codesign --verify --deep --strict --verbose=2 "$app"
fi

# The in-app updater downloads this archive. It must contain the stapled app
# as its single top-level entry.
tar -czf "$tarball" -C staging dedupe.app

# Drag-to-Applications DMG installer.
dmg_root="$work/dmgroot"
mkdir -p "$dmg_root"
cp -R "$app" "$dmg_root/dedupe.app"
ln -s /Applications "$dmg_root/Applications"
hdiutil create -volname "dedupe" -srcfolder "$dmg_root" -ov -format UDZO "$dmg"

if [ "$sign_app" = "1" ]; then
    codesign --force --timestamp --sign "$identity" --keychain "$keychain" "$dmg"
    codesign --verify --verbose=2 "$dmg"
    notarize "$dmg"
    xcrun stapler staple "$dmg"
    xcrun stapler validate "$dmg"
    spctl --assess --type open --context context:primary-signature --verbose=2 "$dmg"
fi

echo "built $tarball and $dmg"
