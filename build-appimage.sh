#!/usr/bin/env bash
# OMA-TreeSize AppImage build (Ubuntu / Arch Linux)
#   ./build-appimage.sh                 build only
#   ./build-appimage.sh --install       build, then install into ~/.local
#   ./build-appimage.sh --install-deps  install build packages first (apt/pacman)
set -euo pipefail
umask 022
cd "$(dirname "$0")"

INSTALL=0
INSTALL_DEPS=0
for arg in "$@"; do
  case "$arg" in
    --install) INSTALL=1 ;;
    --install-deps) INSTALL_DEPS=1 ;;
    *) echo "unknown option: $arg (--install / --install-deps)"; exit 1 ;;
  esac
done

# 1) system packages for Tauri 2 + WebKitGTK
if command -v pacman >/dev/null 2>&1 && ! command -v apt >/dev/null 2>&1; then
  PKGS=(base-devel curl wget file patchelf desktop-file-utils squashfs-tools
        fuse2 xdg-utils webkit2gtk-4.1 gtk3 openssl libappindicator-gtk3 librsvg)
  MISSING=()
  for p in "${PKGS[@]}"; do pacman -Q "$p" >/dev/null 2>&1 || MISSING+=("$p"); done
  if [ "${#MISSING[@]}" -gt 0 ]; then
    echo "missing packages: ${MISSING[*]}"
    if [ "$INSTALL_DEPS" = 1 ]; then
      sudo pacman -S --needed "${MISSING[@]}"
    else
      echo "install them, or re-run with --install-deps:"
      echo "  sudo pacman -S --needed ${MISSING[*]}"
      exit 1
    fi
  fi
else
  PKGS=(build-essential curl wget file patchelf desktop-file-utils squashfs-tools
        libfuse2t64 xdg-utils libwebkit2gtk-4.1-dev libgtk-3-dev
        libssl-dev libayatana-appindicator3-dev librsvg2-dev)
  if ! apt-cache show libfuse2t64 >/dev/null 2>&1; then
    PKGS=("${PKGS[@]/libfuse2t64/libfuse2}")
  fi
  MISSING=()
  for p in "${PKGS[@]}"; do dpkg -s "$p" >/dev/null 2>&1 || MISSING+=("$p"); done
  if [ "${#MISSING[@]}" -gt 0 ]; then
    echo "missing packages: ${MISSING[*]}"
    if [ "$INSTALL_DEPS" = 1 ]; then
      sudo apt update
      sudo apt install -y "${MISSING[@]}"
    else
      echo "install them, or re-run with --install-deps:"
      echo "  sudo apt update && sudo apt install -y ${MISSING[*]}"
      exit 1
    fi
  fi
fi

# 2) Rust / tauri-cli
command -v cargo >/dev/null || { echo "cargo not found. Install Rust from https://rustup.rs first."; exit 1; }
if ! cargo tauri --version >/dev/null 2>&1; then
  echo "installing tauri-cli (first time only, takes a few minutes)..."
  cargo install tauri-cli --version "^2" --locked
fi

# 3) build (icons must be world-readable for appimagetool)
find src-tauri/icons -type f -exec chmod a+r {} +
echo "building AppImage... (log: build-appimage.log)"
export APPIMAGE_EXTRACT_AND_RUN=1
export NO_STRIP=1
set +e
cargo tauri build --bundles appimage --verbose 2>&1 | tee build-appimage.log
BUILD_RC=${PIPESTATUS[0]}
set -e
if [ "$BUILD_RC" -ne 0 ]; then
  echo "build failed (exit $BUILD_RC). Last 60 log lines:"
  tail -n 60 build-appimage.log
  echo "full log: $(pwd)/build-appimage.log"
  exit "$BUILD_RC"
fi

# 4) find the result via cargo metadata (target dir differs per machine)
TARGET_DIR="$(cargo metadata --format-version 1 --no-deps --manifest-path src-tauri/Cargo.toml 2>/dev/null \
  | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p' | head -1)"
APPIMAGE=""
for dir in "$TARGET_DIR" "src-tauri/target" "target" "$HOME/.cache/cargo-target"; do
  [ -n "$dir" ] || continue
  found="$(ls -t "$dir"/release/bundle/appimage/OMA-TreeSize_*.AppImage 2>/dev/null | head -1 || true)"
  if [ -n "$found" ] && [ -f "$found" ]; then APPIMAGE="$found"; break; fi
done
if [ -z "$APPIMAGE" ]; then
  echo "build finished but OMATreeSize AppImage not found."
  echo "check the 'Finished 1 bundle at:' path in build-appimage.log"
  exit 1
fi
chmod +x "$APPIMAGE"
echo "done: $APPIMAGE"

if [ "$INSTALL" = 1 ]; then
  ./install-appimage.sh "$APPIMAGE"
else
  echo "to install: ./install-appimage.sh"
fi
