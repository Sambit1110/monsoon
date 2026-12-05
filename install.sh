#!/bin/sh
# Monsoon installer for macOS and Linux.
set -eu

REPO="Sambit1110/monsoon"

fail() {
  printf '%s\n' "$1" >&2
  exit 1
}

command -v curl >/dev/null 2>&1 || fail "Monsoon's installer needs curl. Install curl, then run this again."

os=$(uname -s)
arch=$(uname -m)
case "$os-$arch" in
  Darwin-arm64 | Darwin-aarch64) target="aarch64-apple-darwin" ;;
  Darwin-x86_64) target="x86_64-apple-darwin" ;;
  Linux-x86_64 | Linux-amd64) target="x86_64-unknown-linux-gnu" ;;
  *) fail "Monsoon doesn't have a version for this computer yet ($os $arch)." ;;
esac

if [ -n "${MONSOON_VERSION:-}" ]; then
  version="$MONSOON_VERSION"
else
  final_url=$(curl -fsSL -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest") || fail "Couldn't find a Monsoon release to download."
  version="${final_url##*/}"
  case "$version" in
    "" | latest | releases) fail "Couldn't find a Monsoon release to download." ;;
  esac
fi

tmp=$(mktemp -d) || fail "Couldn't download Monsoon. Check your internet connection and try again."
trap 'rm -rf "$tmp"' EXIT

url="https://github.com/$REPO/releases/download/$version/monsoon-$version-$target.tar.gz"
curl -fsSL -o "$tmp/monsoon.tar.gz" "$url" || fail "Couldn't download Monsoon. Check your internet connection and try again."
tar -xzf "$tmp/monsoon.tar.gz" -C "$tmp" || fail "Couldn't download Monsoon. Check your internet connection and try again."
[ -f "$tmp/monsoon" ] || fail "Couldn't download Monsoon. Check your internet connection and try again."

bin_dir="$HOME/.monsoon/bin"
mkdir -p "$bin_dir" || fail "Couldn't download Monsoon. Check your internet connection and try again."
mv -f "$tmp/monsoon" "$bin_dir/monsoon" || fail "Couldn't download Monsoon. Check your internet connection and try again."
chmod +x "$bin_dir/monsoon"

path_line='export PATH="$HOME/.monsoon/bin:$PATH"'

add_path() {
  rc="$1"
  if [ -f "$rc" ] && grep -qF "$path_line" "$rc"; then
    return 0
  fi
  printf '\n%s\n' "$path_line" >> "$rc"
}

case "${SHELL:-}" in
  */zsh)
    add_path "$HOME/.zshrc"
    ;;
  */bash)
    add_path "$HOME/.bashrc"
    if [ -f "$HOME/.bash_profile" ]; then
      add_path "$HOME/.bash_profile"
    fi
    ;;
  *)
    add_path "$HOME/.profile"
    ;;
esac

printf 'Monsoon %s is installed. Open a new terminal and type: monsoon --version\n' "$version"
