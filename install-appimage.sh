#!/usr/bin/env bash
# Install OMATreeSize AppImage into the user account (no sudo).
#   ./install-appimage.sh [AppImage path]   (default: newest build result)
#   ./install-appimage.sh --uninstall       remove only what this installed
set -euo pipefail
cd "$(dirname "$0")"

OPT_DIR="$HOME/.local/opt/omatreesize"
BIN_LINK="$HOME/.local/bin/omatreesize"
DESKTOP="$HOME/.local/share/applications/omatreesize.desktop"
ICON_BASE="$HOME/.local/share/icons/hicolor"
ICON="$ICON_BASE/512x512/apps/omatreesize.png"

if [ "${1:-}" = "--uninstall" ]; then
  rm -rf "$OPT_DIR"
  rm -f "$BIN_LINK" "$DESKTOP"
  for size in 32 128 256 512; do
    rm -f "$ICON_BASE/${size}x${size}/apps/omatreesize.png"
  done
  command -v update-desktop-database >/dev/null 2>&1 && \
    update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
  echo "OMA-TreeSize removed (settings in ~/.local/share/omatreesize kept)."
  exit 0
fi

APPIMAGE="${1:-}"
if [ -z "$APPIMAGE" ]; then
  TARGET_DIR="$(cargo metadata --format-version 1 --no-deps --manifest-path src-tauri/Cargo.toml 2>/dev/null \
    | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p' | head -1 || true)"
  for dir in "$TARGET_DIR" "src-tauri/target" "target" "$HOME/.cache/cargo-target"; do
    [ -n "$dir" ] || continue
    found="$(ls -t "$dir"/release/bundle/appimage/OMA-TreeSize_*.AppImage 2>/dev/null | head -1 || true)"
    if [ -n "$found" ]; then APPIMAGE="$found"; break; fi
  done
fi
if [ -z "$APPIMAGE" ] || [ ! -f "$APPIMAGE" ]; then
  echo "OMATreeSize AppImage not found. Build first: ./build-appimage.sh --install-deps"
  exit 1
fi
case "$(basename "$APPIMAGE")" in
  OMATreeSize.AppImage|OMA-TreeSize_*.AppImage) ;;
  *) echo "not an OMATreeSize AppImage: $APPIMAGE"; exit 1 ;;
esac

mkdir -p "$OPT_DIR" "$HOME/.local/bin" "$HOME/.local/share/applications"
install -m 755 "$APPIMAGE" "$OPT_DIR/OMATreeSize.AppImage"
ln -sfn "$OPT_DIR/OMATreeSize.AppImage" "$BIN_LINK"

for size in 32 128 256 512; do
  mkdir -p "$ICON_BASE/${size}x${size}/apps"
  install -m 644 "src-tauri/icons/${size}x${size}.png" \
    "$ICON_BASE/${size}x${size}/apps/omatreesize.png"
done
if [ ! -f "$ICON_BASE/index.theme" ] && [ -f /usr/share/icons/hicolor/index.theme ]; then
  install -m 644 /usr/share/icons/hicolor/index.theme "$ICON_BASE/index.theme"
fi

cat > "$DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Name=OMA-TreeSize
Comment=Folder size tree, largest files, trash with preview
Exec=$OPT_DIR/OMATreeSize.AppImage
Icon=$ICON
Terminal=false
Categories=System;Utility;
StartupWMClass=com.onemoreapp.omatreesize
EOF
chmod 644 "$DESKTOP"
command -v update-desktop-database >/dev/null 2>&1 && \
  update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && \
  gtk-update-icon-cache -f "$ICON_BASE" 2>/dev/null || true

echo "installed: $OPT_DIR/OMATreeSize.AppImage"
echo "run: omatreesize  (or from the app menu: OMA-TreeSize)"
