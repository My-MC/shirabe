#!/bin/bash
set -euo pipefail
umask 022

if [[ $# != 2 ]]; then
  echo "Usage: $0 BUILD_DIRECTORY INSTALLER_DIRECTORY" >&2
  exit 2
fi
if [[ $(uname -s) != Darwin || $(uname -m) != arm64 ]]; then
  echo 'An Apple Silicon macOS build host is required.' >&2
  exit 1
fi

script_dir=$(cd -- "$(dirname -- "$0")" && pwd)
version=$("$script_dir/../version.sh")
if [[ ! $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "macOS packaging requires a numeric X.Y.Z workspace version: $version" >&2
  exit 1
fi
name='Shirabe Meter Suite'
stem=ShirabeMeterSuite-$version-macos-arm64
pkg_id=dev.my-mc.shirabe.meter-suite.pkg
src=$(cd -- "$1" && pwd)
mkdir -p -- "$2"
out=$(cd -- "$2" && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/shirabe-installer.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT

root=$work/payload
app=$root/Applications/$name.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" \
  "$root/Library/Audio/Plug-Ins/VST3" "$root/Library/Audio/Plug-Ins/CLAP" \
  "$work/components" "$work/image" "$work/output"
install -m 755 "$src/shirabe" "$app/Contents/MacOS/shirabe"
ditto "$src/LICENSES" "$app/Contents/Resources/LICENSES"
install -m 644 "$src/README.md" "$app/Contents/Resources/README.md"
install -m 644 "$src/CHANGELOG.md" "$app/Contents/Resources/CHANGELOG.md"
install -m 644 "$script_dir/Info.plist" "$app/Contents/Info.plist"
plutil -replace CFBundleShortVersionString -string "$version" "$app/Contents/Info.plist"
plutil -replace CFBundleVersion -string "$version" "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"

# Preserve the existing plugin bundles, including their identifiers and ad-hoc signatures.
ditto "$src/$name.vst3" "$root/Library/Audio/Plug-Ins/VST3/$name.vst3"
ditto "$src/$name.clap" "$root/Library/Audio/Plug-Ins/CLAP/$name.clap"
chmod -R u=rwX,go=rX "$root"

# Do not allow Installer to relocate a bundle to a copy found elsewhere on disk.
pkgbuild --analyze --root "$root" "$work/components.plist"
index=0
while plutil -extract "$index" xml1 -o /dev/null "$work/components.plist" 2>/dev/null; do
  plutil -replace "$index.BundleIsRelocatable" -bool NO "$work/components.plist"
  index=$((index + 1))
done
test "$index" -gt 0
pkgbuild --root "$root" --install-location / --ownership recommended \
  --component-plist "$work/components.plist" --identifier "$pkg_id" --version "$version" \
  "$work/components/ShirabePayload.pkg"

cat >"$work/Distribution.xml" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
  <title>$name</title>
  <options customize="never" hostArchitectures="arm64"/>
  <domains enable_anywhere="false" enable_currentUserHome="false" enable_localSystem="true"/>
  <choices-outline>
    <line choice="default"/>
  </choices-outline>
  <choice id="default" visible="false">
    <pkg-ref id="$pkg_id"/>
  </choice>
  <pkg-ref id="$pkg_id" version="$version" auth="Root">ShirabePayload.pkg</pkg-ref>
</installer-gui-script>
EOF
productbuild --distribution "$work/Distribution.xml" --package-path "$work/components" \
  "$work/output/$stem.pkg"

cp "$work/output/$stem.pkg" "$work/image/"
install -m 644 "$script_dir/はじめに.txt" "$work/image/はじめに.txt"
hdiutil create -fs HFS+ -format UDZO -volname "$name" -srcfolder "$work/image" "$work/output/$stem.dmg"

# Retain the previous manual ZIP layout, separate from the Installer payload.
ditto "$src" "$work/$stem"
ditto -c -k --keepParent "$work/$stem" "$work/output/$stem.zip"
(
  cd -- "$work/output"
  shasum -a 256 "$stem.pkg" "$stem.dmg" "$stem.zip" >SHA256SUMS.txt
)
mv "$work/output/"* "$out/"
