#!/usr/bin/env bash
# Build a distributable macOS .app bundle for the GPUI Tetris client.
#
# Usage:
#   ./scripts/bundle-macos.sh
#   UNIVERSAL=1 ./scripts/bundle-macos.sh
#   SIGN_IDENTITY="Developer ID Application: Name (TEAMID)" ./scripts/bundle-macos.sh
#
# Environment:
#   VERSION          Bundle version (default: package version from Cargo.toml)
#   BUILD_NUMBER     CFBundleVersion (default: 1)
#   SIGN_IDENTITY    codesign identity, "-" for ad-hoc (default: "-")
#   UNIVERSAL        1 to build arm64 + x86_64 and lipo them together
#   MIN_MACOS        LSMinimumSystemVersion (default: 11.0, matching the binary)
#   TETRIS_API_URL   Default API server baked into the app (env var, else .env)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_NAME="${APP_NAME:-Tetris}"
PACKAGE_NAME="gpui-test"
BUNDLE_ID="${BUNDLE_ID:-io.github.h1pal.tetris}"
BUILD_NUMBER="${BUILD_NUMBER:-1}"
SIGN_IDENTITY="${SIGN_IDENTITY:--}"
UNIVERSAL="${UNIVERSAL:-0}"
MIN_MACOS="${MIN_MACOS:-11.0}"

if [[ -z "${VERSION:-}" ]]; then
  VERSION="$(awk -F'"' '/^version = / { print $2; exit }' "$ROOT/Cargo.toml")"
fi
VERSION="${VERSION:-0.1.0}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "error: macOS app bundles must be built on macOS" >&2
  exit 1
fi

cd "$ROOT"

if [[ "$UNIVERSAL" == "1" ]]; then
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  cargo build --release -p "$PACKAGE_NAME" --target aarch64-apple-darwin
  cargo build --release -p "$PACKAGE_NAME" --target x86_64-apple-darwin
  mkdir -p target/universal/release
  lipo -create \
    "target/aarch64-apple-darwin/release/$PACKAGE_NAME" \
    "target/x86_64-apple-darwin/release/$PACKAGE_NAME" \
    -output "target/universal/release/$PACKAGE_NAME"
  BINARY="target/universal/release/$PACKAGE_NAME"
else
  cargo build --release -p "$PACKAGE_NAME"
  BINARY="target/release/$PACKAGE_NAME"
fi

DIST_DIR="$ROOT/dist"
APP="$DIST_DIR/$APP_NAME.app"
rm -rf -- "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
install -m 755 "$BINARY" "$APP/Contents/MacOS/$APP_NAME"

ICON_ENTRY=""
if [[ -f assets/AppIcon.icns ]]; then
  cp assets/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"
  ICON_ENTRY='  <key>CFBundleIconFile</key><string>AppIcon</string>'
else
  echo "warning: assets/AppIcon.icns not found; bundling without an icon" >&2
fi

cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleName</key><string>$APP_NAME</string>
  <key>CFBundleDisplayName</key><string>GPUI Tetris</string>
  <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
  <key>CFBundleExecutable</key><string>$APP_NAME</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$BUILD_NUMBER</string>
  <key>LSMinimumSystemVersion</key><string>$MIN_MACOS</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.games</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
$ICON_ENTRY
</dict>
</plist>
EOF

plutil -lint "$APP/Contents/Info.plist" >/dev/null

if [[ "$SIGN_IDENTITY" == "-" ]]; then
  codesign --force --sign - "$APP"
else
  codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" "$APP"
fi
codesign --verify --strict --verbose=2 "$APP"

mkdir -p "$DIST_DIR"
ZIP="$DIST_DIR/$APP_NAME-$VERSION.zip"
rm -f -- "$ZIP"
ditto -c -k --sequesterRsrc --keepParent "$APP" "$ZIP"

echo
echo "App: $APP"
echo "Zip: $ZIP"
echo "Arch: $(lipo -archs "$APP/Contents/MacOS/$APP_NAME")"
