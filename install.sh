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
  final_url=$(curl -fsL -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest") || fail "Couldn't find a Monsoon release to download."
  version="${final_url##*/}"
  case "$version" in
    "" | latest | releases) fail "Couldn't find a Monsoon release to download." ;;
  esac
fi

tmp=$(mktemp -d) || fail "Couldn't download Monsoon. Check your internet connection and try again."
trap 'rm -rf "$tmp"' EXIT

url="https://github.com/$REPO/releases/download/$version/monsoon-$version-$target.tar.gz"
curl -fsL -o "$tmp/monsoon.tar.gz" "$url" || fail "Couldn't download Monsoon. Check your internet connection and try again."
tar -xzf "$tmp/monsoon.tar.gz" -C "$tmp" 2>/dev/null || fail "Couldn't download Monsoon. Check your internet connection and try again."
[ -f "$tmp/monsoon" ] || fail "Couldn't download Monsoon. Check your internet connection and try again."

bin_dir="$HOME/.monsoon/bin"
mkdir -p "$bin_dir" 2>/dev/null || fail "Couldn't download Monsoon. Check your internet connection and try again."
mv -f "$tmp/monsoon" "$bin_dir/monsoon" 2>/dev/null || fail "Couldn't download Monsoon. Check your internet connection and try again."
chmod +x "$bin_dir/monsoon" 2>/dev/null || fail "Couldn't download Monsoon. Check your internet connection and try again."

path_line='export PATH="$HOME/.monsoon/bin:$PATH"'
hint="If monsoon isn't found, add $HOME/.monsoon/bin to your PATH."
need_hint=0

add_path() {
  rc="$1"
  if [ -f "$rc" ] && grep -qF "$path_line" "$rc"; then
    return 0
  fi
  { printf '\n%s\n' "$path_line" >> "$rc"; } 2>/dev/null || need_hint=1
}

case "${SHELL:-}" in
  */zsh)
    add_path "$HOME/.zshrc"
    ;;
  */bash)
    add_path "$HOME/.bashrc"
    # Bash login shells read only the first of these that exists, so add to that one.
    login_rc=""
    for f in "$HOME/.bash_profile" "$HOME/.bash_login" "$HOME/.profile"; do
      if [ -f "$f" ]; then
        login_rc="$f"
        break
      fi
    done
    if [ -n "$login_rc" ]; then
      add_path "$login_rc"
    elif [ "$os" = "Darwin" ]; then
      add_path "$HOME/.bash_profile"
    fi
    ;;
  *)
    add_path "$HOME/.profile"
    need_hint=1
    ;;
esac

if [ "$need_hint" = "1" ]; then
  printf '%s\n' "$hint"
fi

printf 'Monsoon %s is installed. Open a new terminal and type: monsoon --version\n' "$version"
