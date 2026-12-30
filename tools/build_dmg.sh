#!/usr/bin/env bash
set -euo pipefail

# Сборка Яндекс Музыка RS в .app и .dmg на macOS (Apple Silicon или Intel).
# Запуск из корня репозитория: ./tools/build_dmg.sh [aarch64-apple-darwin|x86_64-apple-darwin]

TARGET="${1:-}"
APP_NAME="YaShuz"
BIN_NAME="yashuz"
BUNDLE_ID="com.yashuz.app"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"

if [[ -n "$TARGET" ]]; then
  ARCH_TAG="${TARGET%%-*}"
  if [[ "$TARGET" == aarch64-* ]]; then
    export RUSTFLAGS="${RUSTFLAGS:-} -C target-cpu=apple-m1 -C link-arg=-Wl,-dead_strip"
  elif [[ "$TARGET" == x86_64-* ]]; then
    export RUSTFLAGS="${RUSTFLAGS:-} -C target-cpu=x86-64-v2 -C link-arg=-Wl,-dead_strip"
  fi
  echo "==> Building release binary for target: $TARGET (RUSTFLAGS: $RUSTFLAGS)"
  cargo build --release --target "$TARGET"
  BIN_PATH="target/${TARGET}/release/${BIN_NAME}"
else
  ARCH_TAG="$(uname -m)"
  if [[ "$ARCH_TAG" == "arm64" ]]; then
    export RUSTFLAGS="${RUSTFLAGS:-} -C target-cpu=apple-m1 -C link-arg=-Wl,-dead_strip"
  else
    export RUSTFLAGS="${RUSTFLAGS:-} -C target-cpu=x86-64-v2 -C link-arg=-Wl,-dead_strip"
  fi
  echo "==> Building release binary for host macOS architecture: $ARCH_TAG"
  cargo build --release
  BIN_PATH="target/release/${BIN_NAME}"
fi

DIST_DIR="target/macos-dist"
APP_DIR="${DIST_DIR}/${APP_NAME}.app"
DMG_STAGING="${DIST_DIR}/dmg-staging"
DMG_OUT="${DIST_DIR}/YaShuz-${VERSION}-${ARCH_TAG}.dmg"

rm -rf "$APP_DIR" "$DMG_STAGING" "${DIST_DIR}/AppIcon.iconset" "$DMG_OUT"
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources" "${DMG_STAGING}"

cp "$BIN_PATH" "${APP_DIR}/Contents/MacOS/${BIN_NAME}"
chmod +x "${APP_DIR}/Contents/MacOS/${BIN_NAME}"

# Генерация AppIcon.icns из packaging/icons/256.png
ICONSET="${DIST_DIR}/AppIcon.iconset"
mkdir -p "$ICONSET"
SRC_ICON="packaging/icons/256.png"
for sz in 16 32 64 128 256; do
  sips -z "$sz" "$sz" "$SRC_ICON" --out "${ICONSET}/icon_${sz}x${sz}.png" >/dev/null
done
cp "${ICONSET}/icon_32x32.png"   "${ICONSET}/icon_16x16@2x.png"
cp "${ICONSET}/icon_64x64.png"   "${ICONSET}/icon_32x32@2x.png"
cp "${ICONSET}/icon_256x256.png" "${ICONSET}/icon_128x128@2x.png"
sips -z 512 512 "$SRC_ICON" --out "${ICONSET}/icon_256x256@2x.png" >/dev/null
iconutil -c icns "$ICONSET" -o "${APP_DIR}/Contents/Resources/AppIcon.icns"

cat > "${APP_DIR}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>ru</string>
  <key>CFBundleDisplayName</key>
  <string>${APP_NAME}</string>
  <key>CFBundleExecutable</key>
  <string>${BIN_NAME}</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundleIdentifier</key>
  <string>${BUNDLE_ID}</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>${APP_NAME}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>LSApplicationCategoryType</key>
  <string>public.app-category.music</string>
  <key>LSMinimumSystemVersion</key>
  <string>12.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

echo "==> Ad-hoc signing ${APP_DIR}"
codesign --force --deep --sign - "${APP_DIR}"

echo "==> Creating DMG: ${DMG_OUT}"
cp -R "${APP_DIR}" "${DMG_STAGING}/"
ln -s /Applications "${DMG_STAGING}/Applications"

hdiutil create \
  -volname "${APP_NAME}" \
  -srcfolder "${DMG_STAGING}" \
  -ov \
  -format ULMO \
  "${DMG_OUT}"

rm -rf "$DMG_STAGING" "${DIST_DIR}/AppIcon.iconset" "$APP_DIR"
echo "==> Done: ${DMG_OUT}"
