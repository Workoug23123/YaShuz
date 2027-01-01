#!/bin/sh
# One-line Linux installer & updater for YaShuz (.deb and .rpm, x86_64).
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-linux.sh | sh
#   curl -fsSL https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-linux.sh | sh -s -- v1.8.8

set -eu

REPO="Workoug23123/YaShuz"
TAG="${1:-}"

if [ "$(uname -s)" != "Linux" ]; then
    echo "Ошибка: этот скрипт предназначен только для Linux." >&2
    exit 1
fi

ARCH="$(uname -m)"
if [ "$ARCH" != "x86_64" ] && [ "$ARCH" != "amd64" ]; then
    echo "Ошибка: готовые пакеты доступны для x86_64 (обнаружена архитектура: ${ARCH})." >&2
    echo "Вы можете собрать YaShuz из исходников: cargo build --release" >&2
    exit 1
fi

if command -v apt-get >/dev/null 2>&1 || command -v dpkg >/dev/null 2>&1; then
    PKG_EXT=".deb"
    PKG_KIND="deb"
elif command -v dnf >/dev/null 2>&1 || command -v zypper >/dev/null 2>&1 || command -v rpm >/dev/null 2>&1; then
    PKG_EXT=".rpm"
    PKG_KIND="rpm"
else
    echo "Ошибка: не найден поддерживаемый менеджер пакетов (apt/dpkg или dnf/zypper/rpm)." >&2
    exit 1
fi

if [ -n "$TAG" ]; then
    API_URL="https://api.github.com/repos/${REPO}/releases/tags/${TAG}"
else
    API_URL="https://api.github.com/repos/${REPO}/releases/latest"
fi

echo "==> Поиск релиза YaShuz (${PKG_KIND}) на GitHub..."
RELEASE_JSON="$(curl -fsSL -H "Accept: application/vnd.github+json" "$API_URL")"

if command -v python3 >/dev/null 2>&1; then
    PKG_URL="$(printf '%s' "$RELEASE_JSON" | python3 -c '
import json, sys
data = json.load(sys.stdin)
for a in data.get("assets", []):
    name = a.get("name", "")
    if name.endswith(sys.argv[1]):
        print(a.get("browser_download_url", ""))
        sys.exit(0)
sys.exit(1)
' "$PKG_EXT" 2>/dev/null || true)"
    RELEASE_TAG="$(printf '%s' "$RELEASE_JSON" | python3 -c '
import json, sys
print(json.load(sys.stdin).get("tag_name", "latest"))
' 2>/dev/null || echo "latest")"
else
    PKG_URL="$(printf '%s' "$RELEASE_JSON" | grep -oE '"browser_download_url":[[:space:]]*"[^"]+\'"${PKG_EXT}"'"' | head -n 1 | sed -E 's/.*"([^"]+)"$/\1/' || true)"
    RELEASE_TAG="$(printf '%s' "$RELEASE_JSON" | grep -oE '"tag_name":[[:space:]]*"[^"]+"' | head -n 1 | sed -E 's/.*"([^"]+)"$/\1/' || echo "latest")"
fi

if [ -z "$PKG_URL" ]; then
    echo "Ошибка: не найден пакет *${PKG_EXT} в релизе ${RELEASE_TAG}." >&2
    exit 1
fi

TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/yashuz-install.XXXXXX")"
PKG_FILE="${TMP_DIR}/yashuz${PKG_EXT}"

cleanup() {
    rm -rf "$TMP_DIR"
}
trap cleanup EXIT INT TERM

echo "==> Скачивание YaShuz ${RELEASE_TAG} (${PKG_EXT})..."
curl -fL --progress-bar "$PKG_URL" -o "$PKG_FILE"

SUDO=""
if [ "$(id -u)" -ne 0 ]; then
    SUDO="sudo"
fi

echo "==> Установка пакета..."
if [ "$PKG_KIND" = "deb" ]; then
    if command -v apt-get >/dev/null 2>&1; then
        $SUDO apt-get install -y "$PKG_FILE"
    else
        $SUDO dpkg -i "$PKG_FILE"
    fi
else
    if command -v dnf >/dev/null 2>&1; then
        $SUDO dnf install -y "$PKG_FILE"
    elif command -v zypper >/dev/null 2>&1; then
        $SUDO zypper --non-interactive install --allow-unsigned-rpm "$PKG_FILE"
    else
        $SUDO rpm -Uvh "$PKG_FILE"
    fi
fi

echo "==> Готово! YaShuz ${RELEASE_TAG} установлен."
echo "    Запуск: yashuz"
