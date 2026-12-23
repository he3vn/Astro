#!/usr/bin/env sh
set -e

REPO="he3vn/Astro"
OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Darwin)
    case "$ARCH" in
      arm64|aarch64) ASSET="astro-macos-aarch64" ;;
      x86_64) ASSET="astro-macos-x86_64" ;;
      *) echo "Unsupported macOS architecture: $ARCH"; exit 1 ;;
    esac
    ;;
  Linux)
    case "$ARCH" in
      x86_64) ASSET="astro-linux-x86_64" ;;
      *) echo "Unsupported Linux architecture: $ARCH"; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS (download the Windows .exe from GitHub Releases)"
    exit 1
    ;;
esac

URL="https://github.com/$REPO/releases/latest/download/$ASSET"
INSTALL_DIR="/usr/local/bin"
if [ ! -w "$INSTALL_DIR" ]; then
  INSTALL_DIR="$HOME/.local/bin"
  mkdir -p "$INSTALL_DIR"
fi

echo "Downloading $ASSET..."
curl -fsSL "$URL" -o "$INSTALL_DIR/astro"
chmod +x "$INSTALL_DIR/astro"

echo "Installed astro to $INSTALL_DIR/astro"
echo "Starting astro..."
exec "$INSTALL_DIR/astro"
