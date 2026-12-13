#!/bin/sh
# Installs the latest SidFix release into ~/.local/bin (or $SIDFIX_INSTALL_DIR).
# Usage: curl -fsSL https://raw.githubusercontent.com/SidEra-Labs-HQ/sidfix/main/scripts/install.sh | sh
set -eu

repo="SidEra-Labs-HQ/sidfix"
dir="${SIDFIX_INSTALL_DIR:-$HOME/.local/bin}"

case "$(uname -s)" in
  Linux) os="unknown-linux-musl" ;;
  Darwin) os="apple-darwin" ;;
  *) echo "sidfix: unsupported OS $(uname -s). Use 'cargo install sidfix' instead." >&2; exit 1 ;;
esac
case "$(uname -m)" in
  x86_64 | amd64) arch="x86_64" ;;
  arm64 | aarch64) arch="aarch64" ;;
  *) echo "sidfix: unsupported CPU $(uname -m). Use 'cargo install sidfix' instead." >&2; exit 1 ;;
esac

target="$arch-$os"
url="https://github.com/$repo/releases/latest/download/sidfix-$target.tar.gz"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

echo "Downloading $url"
curl -fsSL "$url" -o "$tmp/sidfix.tar.gz"
tar xzf "$tmp/sidfix.tar.gz" -C "$tmp"
mkdir -p "$dir"
install -m 755 "$tmp/sidfix-$target/sidfix" "$dir/sidfix"

echo "Installed sidfix to $dir/sidfix"
case ":$PATH:" in
  *":$dir:"*) ;;
  *) echo "Add $dir to your PATH to use it from anywhere." ;;
esac
echo "Try it:  echo 'fatal: not a git repository' | sidfix"
