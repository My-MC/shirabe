#!/bin/bash
set -euo pipefail

if [[ $# -lt 2 || $# -gt 3 || ($# == 3 && $3 != --ci-install) ]]; then
  echo "Usage: $0 INSTALLER_DIRECTORY BUILD_DIRECTORY [--ci-install]" >&2
  exit 2
fi

check() {
  if ! "$@"; then
    printf 'Check failed:' >&2
    printf ' %q' "$@" >&2
    printf '\n' >&2
    exit 1
  fi
}

version=$("$(dirname -- "$0")/../version.sh")
stem=ShirabeMeterSuite-$version-macos-arm64
out=$(cd -- "$1" && pwd)
pkg=$out/$stem.pkg
zip=$out/$stem.zip
for file in "$out"/*.dmg; do
  if [[ -e $file || -L $file ]]; then
    echo "Unexpected disk image: $file" >&2
    exit 1
  fi
done
for file in "$pkg" "$zip"; do
  if [[ ! -s "$file" ]]; then
    echo "Missing installer output: $file" >&2
    exit 1
  fi
done
(
  cd -- "$out"
  shasum -a 256 -c SHA256SUMS.txt
)

check test "$(uname -s)" = Darwin
check test "$(uname -m)" = arm64
src=$(cd -- "$2" && pwd)
name='Shirabe Meter Suite'
app=Applications/$name.app
vst3=Library/Audio/Plug-Ins/VST3/$name.vst3
clap=Library/Audio/Plug-Ins/CLAP/$name.clap
pkg_id=dev.my-mc.shirabe.meter-suite.pkg
work=$(mktemp -d "${TMPDIR:-/tmp}/shirabe-smoke.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT

verify_bundle() {
  local bundle=$1 binary=$2
  check test -d "$bundle"
  check test -x "$bundle/Contents/MacOS/$binary"
  check test "$(lipo -archs "$bundle/Contents/MacOS/$binary")" = arm64
  codesign --verify --deep --strict --verbose=2 "$bundle"
}

verify_tree() {
  local root=$1 info=$1/$app/Contents/Info.plist key
  verify_bundle "$root/$app" shirabe
  verify_bundle "$root/$vst3" "$name"
  verify_bundle "$root/$clap" "$name"
  check test "$(plutil -extract CFBundlePackageType raw -o - "$info")" = APPL
  check test "$(plutil -extract CFBundleExecutable raw -o - "$info")" = shirabe
  check test "$(plutil -extract CFBundleIdentifier raw -o - "$info")" = dev.my-mc.shirabe.meter-suite
  for key in CFBundleShortVersionString CFBundleVersion; do
    check test "$(plutil -extract "$key" raw -o - "$info")" = "$version"
  done
  diff -qr "$src/$name.vst3" "$root/$vst3"
  diff -qr "$src/$name.clap" "$root/$clap"
  diff -qr "$src/LICENSES" "$root/$app/Contents/Resources/LICENSES"
  check cmp "$src/README.md" "$root/$app/Contents/Resources/README.md"
  check cmp "$src/CHANGELOG.md" "$root/$app/Contents/Resources/CHANGELOG.md"
}

pkgutil --expand-full "$pkg" "$work/expanded"
component=$work/expanded/ShirabePayload.pkg
info=$component/PackageInfo
check test "$(xmllint --xpath 'string(/pkg-info/@install-location)' "$info")" = /
check test "$(xmllint --xpath 'string(/pkg-info/@identifier)' "$info")" = "$pkg_id"
check test "$(xmllint --xpath 'string(/pkg-info/@version)' "$info")" = "$version"
verify_tree "$component/Payload"

mkdir "$work/legacy"
ditto -x -k "$zip" "$work/legacy"
diff -qr "$src" "$work/legacy/$stem"

if [[ ${3:-} == --ci-install ]]; then
  # Only a disposable GitHub-hosted runner may install into the boot volume.
  check test "${GITHUB_ACTIONS:-}" = true
  check test "${RUNNER_ENVIRONMENT:-}" = github-hosted
  for path in "$app" "$vst3" "$clap"; do
    check test ! -e "/$path"
    check test ! -L "/$path"
  done
  if pkgutil --pkg-info "$pkg_id" >/dev/null 2>&1; then
    echo "An existing $pkg_id receipt was found; refusing to install." >&2
    exit 1
  fi
  sudo -n installer -verboseR -pkg "$pkg" -target /
  pkgutil --pkg-info "$pkg_id"
  check test "$(pkgutil --pkg-info-plist "$pkg_id" | plutil -extract pkg-version raw -o - -)" = "$version"
  verify_tree ''
  for path in "$app/Contents/MacOS/shirabe" "$vst3/Contents/MacOS/$name" "$clap/Contents/MacOS/$name"; do
    check test "$(stat -f '%u:%Lp' "/$path")" = 0:755
  done
  check test "$(stat -f '%u:%Lp' "/$app/Contents/Info.plist")" = 0:644
fi

echo 'macOS installer smoke test passed.'
