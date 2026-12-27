#!/bin/sh
# Install or upgrade GPUI Tetris on macOS from GitHub Releases.
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/H1pal/GPUI-Tetris/main/install.sh | sh
#   curl -fsSL .../install.sh | sh -s -- --version 0.1.3
#   curl -fsSL .../install.sh | sh -s -- --dir "$HOME/Applications" --open
set -eu

APP_NAME="Tetris"
REPO="H1pal/GPUI-Tetris"
API_LATEST_URL="https://api.github.com/repos/$REPO/releases/latest"
DEFAULT_INSTALL_DIR="/Applications"

VERSION="${TETRIS_VERSION:-}"
INSTALL_DIR="${TETRIS_INSTALL_DIR:-$DEFAULT_INSTALL_DIR}"
OPEN_AFTER_INSTALL=0
SHOW_HELP=0
workdir=""
backup=""
dest=""

say() {
  printf '%s\n' "$*"
}

warn() {
  printf 'warning: %s\n' "$*" >&2
}

die() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

usage() {
  cat <<'EOF'
Install or upgrade GPUI Tetris on macOS from GitHub Releases.

Usage:
  install.sh [options]

Options:
  --version <version>  Install a specific release (e.g. 0.1.3 or v0.1.3).
                       Default: latest stable release from GitHub.
  --dir <directory>    Install directory (default: /Applications).
  --open               Open Tetris.app after installation.
  -h, --help           Show this help.

Environment:
  TETRIS_VERSION       Same as --version.
  TETRIS_INSTALL_DIR   Same as --dir.

Examples:
  curl -fsSL https://raw.githubusercontent.com/H1pal/GPUI-Tetris/main/install.sh | sh
  curl -fsSL https://raw.githubusercontent.com/H1pal/GPUI-Tetris/main/install.sh \
    | sh -s -- --version 0.1.3 --dir "$HOME/Applications" --open

The installer checks the downloaded bundle version and code signature before
replacing an existing Tetris.app. Settings and records in
~/Library/Application Support/gpui-tetris/ are kept across upgrades.
EOF
}

cleanup() {
  if [ -n "$backup" ] && [ -e "$backup" ]; then
    if [ -n "$dest" ] && [ -e "$dest" ]; then
      rm -rf -- "$dest" 2>/dev/null || true
    fi
    if [ -n "$dest" ]; then
      mv "$backup" "$dest" 2>/dev/null || true
    fi
  fi
  if [ -n "$workdir" ] && [ -e "$workdir" ]; then
    rm -rf -- "$workdir" 2>/dev/null || true
  fi
}

trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP

while [ "$#" -gt 0 ]; do
  case "$1" in
    --version)
      [ "$#" -ge 2 ] || die "--version requires a value"
      VERSION="$2"
      shift 2
      ;;
    --version=*)
      VERSION="${1#--version=}"
      shift
      ;;
    --dir)
      [ "$#" -ge 2 ] || die "--dir requires a value"
      INSTALL_DIR="$2"
      shift 2
      ;;
    --dir=*)
      INSTALL_DIR="${1#--dir=}"
      shift
      ;;
    --open)
      OPEN_AFTER_INSTALL=1
      shift
      ;;
    -h|--help)
      SHOW_HELP=1
      shift
      ;;
    *)
      die "unknown option: $1 (use --help)"
      ;;
  esac
done

if [ "$SHOW_HELP" -eq 1 ]; then
  usage
  exit 0
fi

[ "$(uname -s)" = "Darwin" ] || die "GPUI Tetris installer supports macOS only (found $(uname -s))"

for tool in curl unzip ditto mktemp pgrep codesign; do
  command -v "$tool" >/dev/null 2>&1 || die "required command not found: $tool"
done
[ -x /usr/libexec/PlistBuddy ] || die "required tool not found: /usr/libexec/PlistBuddy"

if [ -z "$VERSION" ]; then
  say "Checking the latest release..."
  release_json="$(curl -fsSL --connect-timeout 15 \
    -H 'Accept: application/vnd.github+json' \
    -H 'User-Agent: gpui-tetris-installer' \
    "$API_LATEST_URL")" || die "failed to query the latest release from GitHub"
  tag="$(printf '%s\n' "$release_json" \
    | tr ',' '\n' \
    | sed -n 's/^[[:space:]]*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' \
    | head -n 1)"
  [ -n "$tag" ] || die "could not find tag_name in the GitHub release response"
else
  case "$VERSION" in
    v*|V*)
      tag="v${VERSION#?}"
      ;;
    *)
      tag="v$VERSION"
      ;;
  esac
fi

version="${tag#v}"
printf '%s' "$version" | grep -Eq '^[0-9]+(\.[0-9]+){1,3}([-+][0-9A-Za-z.-]+)?$' \
  || die "invalid version '$version' (expected e.g. 0.1.3 or v0.1.3)"

asset_url="https://github.com/$REPO/releases/download/$tag/Tetris-$version.zip"
workdir="$(mktemp -d "${TMPDIR:-/tmp}/gpui-tetris-install.XXXXXX")"
mkdir -p "$workdir/extract"

say "Downloading v$version from GitHub Releases..."
zip_path="$workdir/Tetris-$version.zip"
curl -fsSL --connect-timeout 15 -o "$zip_path" "$asset_url" \
  || die "failed to download $asset_url"

unzip -q "$zip_path" -d "$workdir/extract" || die "failed to extract Tetris-$version.zip"
app_src="$workdir/extract/$APP_NAME.app"
[ -d "$app_src" ] || die "archive did not contain $APP_NAME.app"

plist="$app_src/Contents/Info.plist"
[ -f "$plist" ] || die "missing Info.plist in $APP_NAME.app"
bundle_version="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$plist" 2>/dev/null || true)"
if [ "$bundle_version" != "$version" ]; then
  die "app version mismatch: expected $version, found ${bundle_version:-unknown}"
fi

codesign --verify --strict "$app_src" >/dev/null 2>&1 \
  || die "downloaded $APP_NAME.app failed code signature verification"
say "Verified $APP_NAME.app v$bundle_version (code signature valid)."

[ -n "$INSTALL_DIR" ] || die "install directory must not be empty"
case "$INSTALL_DIR" in
  /*) ;;
  *) die "install directory must be an absolute path: $INSTALL_DIR" ;;
esac

if [ ! -d "$INSTALL_DIR" ]; then
  mkdir -p "$INSTALL_DIR" 2>/dev/null \
    || die "cannot create install directory: $INSTALL_DIR (try --dir \"\$HOME/Applications\")"
fi
[ -w "$INSTALL_DIR" ] \
  || die "install directory is not writable: $INSTALL_DIR (try sudo or --dir \"\$HOME/Applications\")"

dest="$INSTALL_DIR/$APP_NAME.app"
if pgrep -x "$APP_NAME" >/dev/null 2>&1; then
  die "$APP_NAME is running. Quit it before installing."
fi

if [ -e "$dest" ]; then
  backup="$INSTALL_DIR/.$APP_NAME.app.backup.$$"
  rm -rf -- "$backup"
  mv "$dest" "$backup" || die "failed to back up existing $dest"
fi

if ! ditto "$app_src" "$dest"; then
  die "failed to copy $APP_NAME.app to $dest"
fi

if [ -n "$backup" ]; then
  rm -rf -- "$backup"
  backup=""
fi

xattr -dr com.apple.quarantine "$dest" 2>/dev/null || true

say "Installed $APP_NAME.app v$bundle_version to $dest"
if [ "$OPEN_AFTER_INSTALL" -eq 1 ]; then
  open "$dest" || warn "failed to open $dest"
fi
