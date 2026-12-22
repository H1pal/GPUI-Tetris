#!/usr/bin/env bash
# Decide whether a commit range needs a new Fly.io server deployment.
#
# Usage:
#   ./scripts/changed-server-image.sh <before-sha> <after-sha>
#
# Prints "true" when anything baked into the server image changed and "false"
# when the range only touched docs, client code, or the client package version.
# ci.yml deploys on "true" and skips deploy on "false".
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: $0 <before-sha> <after-sha>" >&2
  exit 2
fi

BEFORE="$1"
AFTER="$2"

# Dockerfile copies these paths into the image, so a change needs a rebuild.
# src/ is copied too, but it only builds the client package, so the server
# binary is unaffected.
IMAGE_INPUTS=(server Dockerfile .dockerignore fly.toml)

# The root manifests are copied as well. A release only bumps the client
# package version, which cannot change the server binary, so that single line
# is ignored. Every other manifest change is treated as deploy-worthy.
drop_client_version_from_manifest() {
  awk 'BEGIN { dropped = 0 } !dropped && /^version = / { dropped = 1; next } { print }'
}

drop_client_version_from_lock() {
  awk '
    /^\[\[package\]\]$/ { package = "" }
    /^name = "gpui-test"$/ { package = "gpui-test"; print; next }
    package == "gpui-test" && /^version = / { package = ""; next }
    { print }
  '
}

if ! git cat-file -e "${BEFORE}^{commit}" 2>/dev/null \
  || ! git cat-file -e "${AFTER}^{commit}" 2>/dev/null; then
  # New branch, force push, or shallow history: deploy instead of guessing.
  echo true
  exit 0
fi

if [ -n "$(git diff --name-only "$BEFORE" "$AFTER" -- "${IMAGE_INPUTS[@]}")" ]; then
  echo true
  exit 0
fi

if ! diff -q <(git show "${BEFORE}:Cargo.toml" | drop_client_version_from_manifest) \
  <(git show "${AFTER}:Cargo.toml" | drop_client_version_from_manifest) >/dev/null; then
  echo true
  exit 0
fi

if ! diff -q <(git show "${BEFORE}:Cargo.lock" | drop_client_version_from_lock) \
  <(git show "${AFTER}:Cargo.lock" | drop_client_version_from_lock) >/dev/null; then
  echo true
  exit 0
fi

echo false
