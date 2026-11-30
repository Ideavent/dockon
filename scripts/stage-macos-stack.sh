#!/usr/bin/env bash
set -euo pipefail

stage=${1:?Supply a macOS installer staging directory}
target=${2:?Supply a macOS Rust target}
work=${3:?Supply the runtime staging directory}
if [[ $(uname -s) != Darwin ]]; then
  echo "Stage macOS runtimes on a Mac." >&2
  exit 1
fi
case "$target" in
  aarch64-apple-darwin)
    cpu=arm64
    node_arch=arm64
    caddy_arch=arm64
    node_hash=1d64136c8a43d648d1b3bad10797a4c995b1ca032d2bde8799de43b37f058fe5
    caddy_hash=166a8fdd183dc597ebe3a12d71e2e8eb313ab673ae8d3e286cb92bb0078d04233c23347543f7d7e8285b44136416e6718b0d106afe973de8ede4d81b6809c6bb
    ;;
  x86_64-apple-darwin)
    cpu=x86_64
    node_arch=x64
    caddy_arch=amd64
    node_hash=4daeec962855c1a6e66cda398a25037319dc1bbd4a0939188b3547afbbfb6490
    caddy_hash=c36155058098d916a2f3049be3ade6ccb0a1cb0cf3cb50ee8806ea67d5249e567cf053024a5a4d2d50df5ec338c84c52aae1dfb147dfc62cabe1574a36d39282
    ;;
  *) echo "Unsupported macOS target: $target" >&2; exit 1 ;;
esac

if ! command -v brew >/dev/null; then
  echo "Install Homebrew on the build Mac to prepare the bundled PHP, Apache and Nginx binaries." >&2
  exit 1
fi
export HOMEBREW_NO_INSTALL_CLEANUP=1
for formula in php httpd nginx dylibbundler ca-certificates; do
  if ! brew list --versions "$formula" >/dev/null; then
    brew install "$formula"
  fi
done

mkdir -p "$stage"
stage=$(cd "$stage" && pwd -P)
cache="$stage/../stack-downloads"
mkdir -p "$cache"
bin="$work/MacOS"
libraries="$work/Frameworks"
resources="$work/Resources"
mkdir -p "$bin" "$resources/node/lib/node_modules" "$resources/apache" "$resources/licenses"

download() {
  local url=$1 hash=$2 algorithm=$3 path="$cache/${1##*/}"
  if ! printf '%s  %s\n' "$hash" "$path" | shasum -a "$algorithm" -c --status; then
    local pending="$work/${url##*/}"
    curl --fail --silent --show-error --location --retry 2 \
      --proto '=https' --proto-redir '=https' --output "$pending" "$url"
    printf '%s  %s\n' "$hash" "$pending" | shasum -a "$algorithm" -c --status
    mv "$pending" "$path"
  fi
}

node_release="node-v24.22.3-darwin-$node_arch"
download "https://nodejs.org/dist/v24.22.3/$node_release.tar.xz" "$node_hash" 256
tar -xJf "$cache/$node_release.tar.xz" -C "$work"
install -m 755 "$work/$node_release/bin/node" "$bin/node"
cp -R "$work/$node_release/lib/node_modules/npm" "$resources/node/lib/node_modules/"
install -m 644 "$work/$node_release/LICENSE" "$resources/licenses/Node.js.txt"

caddy_archive="caddy_2.11.9_mac_$caddy_arch.tar.gz"
download "https://github.com/caddyserver/caddy/releases/download/v2.11.9/$caddy_archive" "$caddy_hash" 512
mkdir "$work/caddy"
tar -xzf "$cache/$caddy_archive" -C "$work/caddy"
install -m 755 "$work/caddy/caddy" "$bin/caddy"
install -m 644 "$work/caddy/LICENSE" "$resources/licenses/Caddy.txt"

php=$(brew --prefix php)
apache=$(brew --prefix httpd)
nginx=$(brew --prefix nginx)
install -m 755 "$php/bin/php" "$bin/php"
install -m 755 "$php/bin/php-cgi" "$bin/php-cgi"
install -m 755 "$apache/bin/httpd" "$bin/httpd"
install -m 755 "$nginx/bin/nginx" "$bin/nginx"
install -m 644 "$(brew --prefix)/etc/httpd/mime.types" "$resources/apache/mime.types"
install -m 644 "$(brew --prefix ca-certificates)/share/ca-certificates/cacert.pem" "$resources/ca-certificates.pem"

# dylibbundler rewrites the Homebrew library links before Tauri signs the final bundle.
fix=(-x "$bin/php" -x "$bin/php-cgi" -x "$bin/httpd" -x "$bin/nginx")
modules=(mpm_prefork authz_core dir mime proxy proxy_fcgi)
for module in "${modules[@]}"; do
  install -m 755 "$apache/lib/httpd/modules/mod_$module.so" "$work/mod_$module.dylib"
  fix+=(-x "$work/mod_$module.dylib")
done
"$(brew --prefix dylibbundler)/bin/dylibbundler" -b -cd -d "$libraries" \
  -p '@executable_path/../Frameworks/' "${fix[@]}"
for module in "${modules[@]}"; do
  mv "$work/mod_$module.dylib" "$libraries/"
done

{
  printf '%s\n' php httpd nginx ca-certificates
  for formula in php httpd nginx; do brew deps --installed "$formula"; done
} | sort -u | while IFS= read -r formula; do
  prefix=$(brew --prefix "$formula")
  destination="$resources/licenses/${formula##*/}"
  mkdir -p "$destination"
  for notice in "$prefix"/LICENSE* "$prefix"/COPYING* "$prefix"/NOTICE* "$prefix"/README.REDIST*; do
    if [[ -f "$notice" ]]; then install -m 644 "$notice" "$destination/"; fi
  done
  if [[ -f "$prefix/INSTALL_RECEIPT.json" ]]; then
    install -m 644 "$prefix/INSTALL_RECEIPT.json" "$destination/"
  fi
done

for executable in "$bin"/* "$libraries"/*.dylib; do
  lipo -verify_arch "$cpu" "$executable"
  otool -arch "$cpu" -l "$executable" |
    awk '$1 == "cmd" {command = $2} command == "LC_BUILD_VERSION" && $1 == "minos" {print $2} command == "LC_VERSION_MIN_MACOSX" && $1 == "version" {print $2}' >> "$work/minimum-versions"
  otool -arch "$cpu" -L "$executable" | awk 'NR > 1 {sub(/^[[:space:]]+/, ""); sub(/ \(compatibility version.*/, ""); print}' |
    while IFS= read -r dependency; do
      case "$dependency" in
        /usr/lib/*|/System/Library/*) ;;
        @executable_path/../Frameworks/*)
          test -f "$libraries/${dependency##*/}" ;;
        *) echo "Unbundled library in ${executable##*/}: $dependency" >&2; exit 1 ;;
      esac
    done
done
"$bin/node" --version
"$bin/node" "$resources/node/lib/node_modules/npm/bin/npm-cli.js" --version
"$bin/php" -n --version
"$bin/php-cgi" -n --version
"$bin/httpd" -v
"$bin/nginx" -v
"$bin/caddy" version

for runtime in php php-cgi httpd nginx node caddy; do
  install -m 755 "$bin/$runtime" "$stage/$runtime-$target"
done

node - "$work/bundle.json" "$resources" "$libraries" "$work/minimum-versions" <<'JS'
const fs = require("node:fs");
const path = require("node:path");
const [config, resources, libraries, targets] = process.argv.slice(2);
const versions = fs.readFileSync(targets, "utf8").trim().split(/\s+/);
const minimumSystemVersion = versions.sort((a, b) =>
  b.localeCompare(a, undefined, { numeric: true }),
)[0];
if (!/^\d+\.\d+(?:\.\d+)?$/.test(minimumSystemVersion)) {
  throw new Error("Could not determine the macOS deployment target for the bundle");
}
fs.writeFileSync(config, JSON.stringify({
  bundle: {
    resources: { [resources + "/"]: "runtimes/" },
    macOS: {
      minimumSystemVersion,
      frameworks: fs.readdirSync(libraries).filter(name => name.endsWith(".dylib"))
        .sort().map(name => path.join(libraries, name)),
    },
  },
}));
JS
