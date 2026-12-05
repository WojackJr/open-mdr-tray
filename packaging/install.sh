#!/usr/bin/env bash
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="${HOME}/.local/bin"
APP_DIR="${HOME}/.local/share/applications"
ICON_SVG_DIR="${HOME}/.local/share/icons/hicolor/scalable/apps"
ICON_PNG_DIR="${HOME}/.local/share/icons/hicolor/256x256/apps"
SYSTEMD_DIR="${HOME}/.config/systemd/user"

mkdir -p "${BIN_DIR}" "${APP_DIR}" "${ICON_SVG_DIR}" "${ICON_PNG_DIR}" "${SYSTEMD_DIR}"

install -Dm755 "${HERE}/open-mdr-tray" "${BIN_DIR}/open-mdr-tray"
install -Dm644 "${HERE}/open-mdr-tray.desktop" "${APP_DIR}/open-mdr-tray.desktop"
install -Dm644 "${HERE}/open-mdr-tray.svg" "${ICON_SVG_DIR}/open-mdr-tray.svg"
install -Dm644 "${HERE}/open-mdr-tray.png" "${ICON_PNG_DIR}/open-mdr-tray.png"

if [ -f "${HERE}/open-mdr-tray.service" ]; then
  sed "s|^ExecStart=.*|ExecStart=${BIN_DIR}/open-mdr-tray|" "${HERE}/open-mdr-tray.service" > "${SYSTEMD_DIR}/open-mdr-tray.service"
fi

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "${APP_DIR}" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "${HOME}/.local/share/icons/hicolor" >/dev/null 2>&1 || true
fi

echo "Installed open-mdr-tray to ${BIN_DIR}/open-mdr-tray"
echo "Run 'open-mdr-tray' or enable autostart with: systemctl --user enable --now open-mdr-tray"
