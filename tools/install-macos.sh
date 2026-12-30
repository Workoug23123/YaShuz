#!/bin/sh
# One-line macOS installer & updater for YaShuz (Apple Silicon M1–M6).
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-macos.sh | sh
#   curl -fsSL https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-macos.sh | sh -s -- v1.7.0

set -eu

REPO="Workoug23123/YaShuz"
APP_NAME="YaShuz.app"
DEST_DIR="/Applications"
DEST_APP="${DEST_DIR}/${APP_NAME}"
TAG="${1:-}"

if [ "$(uname -s)" != "Darwin" ]; then
    echo "Ошибка: этот скрипт предназначен только для macOS." >&2
    exit 1
fi

ARCH="$(uname -m)"
if [ "$ARCH" != "arm64" ]; then
    echo "Предупреждение: официальные сборки YaShuz собраны для Apple Silicon (arm64), текущая архитектура: $ARCH." >&2
fi

if [ -n "$TAG" ]; then
    API_URL="https://api.github.com/repos/${REPO}/releases/tags/${TAG}"
else
    API_URL="https://api.github.com/repos/${REPO}/releases/latest"
fi

echo "==> Поиск релиза YaShuz на GitHub..."
RELEASE_JSON="$(curl -fsSL -H "Accept: application/vnd.github+json" "$API_URL")"

DMG_URL="$(printf '%s' "$RELEASE_JSON" | /usr/bin/python3 -c '
import json, sys
data = json.load(sys.stdin)
for a in data.get("assets", []):
    name = a.get("name", "")
    if name.endswith("-aarch64.dmg"):
        print(a.get("browser_download_url", ""))
        sys.exit(0)
sys.exit(1)
' 2>/dev/null || true)"

RELEASE_TAG="$(printf '%s' "$RELEASE_JSON" | /usr/bin/python3 -c '
import json, sys
print(json.load(sys.stdin).get("tag_name", "latest"))
' 2>/dev/null || echo "latest")"

if [ -z "$DMG_URL" ]; then
    echo "Ошибка: не найден файл *-aarch64.dmg в релизе ${RELEASE_TAG}." >&2
    exit 1
fi

TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/yashuz-install.XXXXXX")"
MOUNT_DIR="${TMP_DIR}/mnt"
DMG_PATH="${TMP_DIR}/YaShuz.dmg"

cleanup() {
    if [ -d "$MOUNT_DIR" ] && mount | grep -q "$MOUNT_DIR"; then
        hdiutil detach "$MOUNT_DIR" -quiet -force >/dev/null 2>&1 || true
    fi
    rm -rf "$TMP_DIR"
}
trap cleanup EXIT INT TERM

echo "==> Скачивание YaShuz ${RELEASE_TAG}..."
curl -fL --progress-bar "$DMG_URL" -o "$DMG_PATH"

echo "==> Монтирование образа..."
mkdir -p "$MOUNT_DIR"
hdiutil attach "$DMG_PATH" -nobrowse -quiet -mountpoint "$MOUNT_DIR"

SRC_APP="${MOUNT_DIR}/${APP_NAME}"
if [ ! -d "$SRC_APP" ]; then
    echo "Ошибка: ${APP_NAME} не найден внутри DMG." >&2
    exit 1
fi

if pgrep -x "yashuz" >/dev/null 2>&1; then
    echo "==> Закрытие запущенного YaShuz..."
    pkill -x "yashuz" >/dev/null 2>&1 || true
    sleep 1
fi

echo "==> Установка в ${DEST_APP}..."
if [ -w "$DEST_DIR" ]; then
    rm -rf "$DEST_APP"
    ditto "$SRC_APP" "$DEST_APP"
    xattr -cr "$DEST_APP" >/dev/null 2>&1 || true
else
    echo "    (потребуется пароль администратора для записи в ${DEST_DIR})"
    sudo rm -rf "$DEST_APP"
    sudo ditto "$SRC_APP" "$DEST_APP"
    sudo xattr -cr "$DEST_APP" >/dev/null 2>&1 || true
fi

echo "==> Готово! YaShuz ${RELEASE_TAG} установлен и очищен от карантина Gatekeeper."
echo "    Запуск: open -a YaShuz"
