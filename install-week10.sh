#!/usr/bin/env sh
set -e

REPO="he3vn/Astro"
OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Darwin)
    case "$ARCH" in
      arm64|aarch64) ASSET="astro-week10-macos-aarch64" ;;
      x86_64) ASSET="astro-week10-macos-x86_64" ;;
      *) echo "Unsupported macOS architecture: $ARCH"; exit 1 ;;
    esac
    ;;
  Linux)
    case "$ARCH" in
      x86_64) ASSET="astro-week10-linux-x86_64" ;;
      *) echo "Unsupported Linux architecture: $ARCH"; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS (Windows: download the week10 setup exe from GitHub Releases)"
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
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "Note: add $INSTALL_DIR to your PATH to run 'astro' from anywhere." ;;
esac

echo "Starting astro..."
if [ -r /dev/tty ]; then
  exec "$INSTALL_DIR/astro" < /dev/tty
else
  exec "$INSTALL_DIR/astro"
fi
