#!/usr/bin/env bash
set -euo pipefail

dmg=${1:?Supply the Dockon DMG path}
test_dir=$(mktemp -d /tmp/dockon-dmg.XXXXXX)
mount="$test_dir/mount"
mkdir "$mount"
export DOCKON_DATA_DIR="$test_dir/data"
export DOCKON_WWW_DIR="$test_dir/www"
pid=""
ctl=""
cleanup() {
  if [[ -n "$ctl" ]]; then "$ctl" shutdown >/dev/null 2>&1 || true; fi
  if [[ -n "$pid" ]]; then
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
  fi
  hdiutil detach "$mount" -quiet || true
}
trap cleanup EXIT

hdiutil attach "$dmg" -readonly -nobrowse -mountpoint "$mount" -quiet
app=("$mount"/*.app)
codesign --verify --deep --strict --verbose=2 "${app[0]}"
if [[ ${DOCKON_REQUIRE_NOTARIZATION:-0} == 1 ]]; then
  xcrun stapler validate "${app[0]}"
  spctl --assess --type execute --verbose=2 "${app[0]}"
fi
bin="${app[0]}/Contents/MacOS"
desktop=$(/usr/libexec/PlistBuddy -c 'Print CFBundleExecutable' "${app[0]}/Contents/Info.plist")
for binary in "$desktop" dockon-daemon dockon-runner dockon-hosts-helper dockonctl php php-cgi httpd nginx node caddy; do
  test -x "$bin/$binary"
  lipo "$bin/$binary" -verify_arch "$(uname -m)"
done

ctl="$bin/dockonctl"
"$bin/$desktop" >"$test_dir/desktop.log" 2>&1 &
pid=$!
for ((attempt=0; attempt<60; attempt++)); do
  if "$ctl" health >/dev/null 2>&1; then break; fi
  kill -0 "$pid" 2>/dev/null || break
  sleep 1
done
if ! "$ctl" health; then
  cat "$test_dir/desktop.log" >&2
  exit 1
fi

node "$(dirname "$0")/bundled-runtime-smoke.mjs" "$test_dir"
