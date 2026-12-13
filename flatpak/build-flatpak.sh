#!/usr/bin/env bash
set -euo pipefail

# Build and optionally bundle Fallacy Classroom as a Flatpak on Linux.
# Usage:
#   ./flatpak/build-flatpak.sh             # Build and install to --user
#   ./flatpak/build-flatpak.sh --bundle    # Also create fallacy-classroom.flatpak

APP_ID="io.github.fallacyclassroom.FallacyClassroom"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
BUILD_DIR="${PROJECT_ROOT}/flatpak-build"
REPO_DIR="${PROJECT_ROOT}/flatpak-repo"
MAKE_BUNDLE=false

if [[ "${1:-}" == "--bundle" ]]; then
  MAKE_BUNDLE=true
fi

cd "${PROJECT_ROOT}"

for cmd in cargo flatpak flatpak-builder; do
  if ! command -v "${cmd}" >/dev/null 2>&1; then
    echo "Error: '${cmd}' is required to build the Flatpak." >&2
    exit 1
  fi
done

echo "==> Installing required Freedesktop runtime and Rust SDK extension (if missing)..."
flatpak install --user -y flathub \
  org.freedesktop.Platform//24.08 \
  org.freedesktop.Sdk//24.08 \
  org.freedesktop.Sdk.Extension.rust-stable//24.08 || true

echo "==> Vendoring Cargo dependencies for offline Flatpak build..."
mkdir -p .cargo
cargo vendor vendor > .cargo/config.toml

echo "==> Building Flatpak with flatpak-builder..."
flatpak-builder \
  --force-clean \
  --user \
  --install \
  --repo="${REPO_DIR}" \
  "${BUILD_DIR}" \
  "${SCRIPT_DIR}/${APP_ID}.vendored.yml"

if [[ "${MAKE_BUNDLE}" == "true" ]]; then
  echo "==> Exporting single-file bundle fallacy-classroom.flatpak..."
  flatpak build-bundle \
    "${REPO_DIR}" \
    "${PROJECT_ROOT}/fallacy-classroom.flatpak" \
    "${APP_ID}"
  echo "Bundle created: ${PROJECT_ROOT}/fallacy-classroom.flatpak"
fi

echo "==> Done! Launch the app with:"
echo "    flatpak run ${APP_ID}"
