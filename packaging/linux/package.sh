#!/usr/bin/env bash
# Build the Linux release assets: a portable tar.gz used by in-app updates
# and a Debian package for Debian/Ubuntu users.
set -euo pipefail

tag="${1:?release tag, e.g. v0.1.4}"
target="${2:?rust target, e.g. x86_64-unknown-linux-gnu}"
platform="${3:?updater platform, e.g. linux-x86_64}"

version="${tag#v}"
script_dir="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$script_dir/../.." && pwd)"
cd "$root"

binary="${DEDUPE_BINARY:-target/$target/release/dedupe}"
name="dedupe-$tag-$platform"
stage="staging/dedupe"

if [ ! -f "$binary" ]; then
    echo "error: built binary not found at $binary" >&2
    exit 1
fi

rm -rf staging/dedupe staging/deb
mkdir -p "$stage/nsh/assets" dist
cp "$binary" "$stage/dedupe"
chmod 755 "$stage/dedupe"
cp assets/updater.json "$stage/nsh/assets/nsh-updater.json"
printf '{"id":"com.naterminch.dedupe","name":"dedupe","version":"%s"}\n' "$version" \
    > "$stage/nsh/app.json"
cp assets/dedupe.desktop "$stage/dedupe.desktop"
cp assets/icons/dedupe.png "$stage/dedupe.png"

tar -czf "dist/$name.tar.gz" -C staging dedupe

pkg="staging/deb"
mkdir -p \
    "$pkg/DEBIAN" \
    "$pkg/usr/lib/dedupe" \
    "$pkg/usr/bin" \
    "$pkg/usr/share/applications" \
    "$pkg/usr/share/icons/hicolor/256x256/apps" \
    "$pkg/usr/share/doc/dedupe"
cp "$stage/dedupe" "$pkg/usr/lib/dedupe/dedupe"
cp -R "$stage/nsh" "$pkg/usr/lib/dedupe/nsh"
ln -s ../lib/dedupe/dedupe "$pkg/usr/bin/dedupe"
cp assets/dedupe.desktop "$pkg/usr/share/applications/dedupe.desktop"
cp assets/icons/dedupe.png "$pkg/usr/share/icons/hicolor/256x256/apps/dedupe.png"
cp LICENSE "$pkg/usr/share/doc/dedupe/copyright"

installed_kb="$(du -sk "$pkg/usr" | cut -f1)"
cat > "$pkg/DEBIAN/control" <<CONTROL
Package: dedupe
Version: $version
Section: utils
Priority: optional
Architecture: amd64
Installed-Size: $installed_kb
Depends: libgtk-4-1, libgstreamer1.0-0, libgstreamer-plugins-base1.0-0, libwayland-client0
Recommends: ffmpeg
Maintainer: naterminch <naterminch@users.noreply.github.com>
Homepage: https://github.com/naterminch/dedupe
Description: Find and remove duplicate files
 dedupe finds duplicate files (including images and videos) by content hash,
 with media metadata comparison, and removes or consolidates them safely.
CONTROL

dpkg-deb --build --root-owner-group "$pkg" "dist/dedupe_${version}_amd64.deb"
echo "built dist/$name.tar.gz and dist/dedupe_${version}_amd64.deb"
