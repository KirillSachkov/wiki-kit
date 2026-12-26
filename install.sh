#!/bin/sh
# Installs or updates wiki-kit. Repeating it is safe: bases and settings stay.
#   curl -fsSL https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.sh | sh
#   … | sh -s -- --version 0.1.0    this version instead of the newest
# In a clone, ./install.sh builds the program from the source instead of downloading it.
# Remove everything again: wiki-kit uninstall
set -eu

stop() { printf '%s\n' "$1" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || stop "$1 is needed: $2"; }

# All of it is a function, so half a download runs nothing.
main() {
  releases=${WIKI_KIT_RELEASES:-https://github.com/KirillSachkov/wiki-kit/releases}
  version=''
  while [ $# -gt 0 ]; do
    case "$1" in
      --version) [ $# -gt 1 ] || stop '--version needs a number'; version=${2#v}; shift ;;
      *) stop "install.sh takes --version, not $1" ;;
    esac
    shift
  done

  case "$0" in
    *install.sh)
      here=$(cd "$(dirname "$0")" && pwd)
      if [ -f "$here/Cargo.toml" ]; then
        [ -z "$version" ] || stop 'In a clone the version is the one checked out: git checkout v<version>'
        need cargo https://rustup.rs
        (cd "$here" && cargo build --release --locked)
        exec "${CARGO_TARGET_DIR:-$here/target}/release/wiki-kit" setup
      fi ;;
  esac

  need curl https://curl.se
  need tar 'install it with the packages of your system'
  case "$(uname -s) $(uname -m)" in
    'Darwin arm64') name=macos-arm64 ;;
    # A shell under Rosetta says x86_64 on Apple Silicon too.
    'Darwin x86_64')
      if [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || true)" = 1 ]; then name=macos-arm64; else name=macos-x64; fi ;;
    'Linux x86_64') name=linux-x64 ;;
    'Linux aarch64' | 'Linux arm64') name=linux-arm64 ;;
    MINGW* | MSYS* | CYGWIN*) stop 'On Windows run in PowerShell: irm https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.ps1 | iex' ;;
    *) stop "There is no build for $(uname -s) $(uname -m). With Rust it builds from the source: git clone https://github.com/KirillSachkov/wiki-kit && ./wiki-kit/install.sh" ;;
  esac
  if [ -n "$version" ]; then from=$releases/download/v$version; else from=$releases/latest/download; fi

  dir=$(mktemp -d)
  trap 'rm -rf "$dir"' EXIT
  trap 'exit 1' INT TERM
  file=wiki-kit-$name.tar.gz
  printf 'Downloading %s\n' "$from/$file"
  curl -fsSL --retry 2 -o "$dir/$file" "$from/$file" || stop 'The download failed'
  curl -fsSL --retry 2 -o "$dir/SHA256SUMS" "$from/SHA256SUMS" || stop 'The download of the checksums failed'
  grep " $file\$" "$dir/SHA256SUMS" > "$dir/sum" || stop "SHA256SUMS doesn't name $file"
  if command -v sha256sum >/dev/null 2>&1; then sum=sha256sum; else sum='shasum -a 256'; fi
  (cd "$dir" && $sum -c sum >/dev/null 2>&1) || stop "The checksum of $file is wrong, nothing is installed"
  tar -xzf "$dir/$file" -C "$dir"
  "$dir/wiki-kit/wiki-kit" setup
}
main "$@"
