#!/usr/bin/env bash
# Verify a finished draft release and flip it to the public Latest release.
#
# Usage: publish_release_draft.sh <version>
# Shared by the full release run (after every platform built) and by the
# publish_draft dispatch, which publishes a draft that an earlier build-only
# run already completed, without rebuilding it.
#
# CRISPSORTER_ALLOW_UNSIGNED_WINDOWS=true accepts the unsigned-labeled Windows
# portable ZIP and states that in the release notes. macOS Developer ID
# signing and notarization stay mandatory either way.
set -euo pipefail
VERSION="${1:?version required}"
TAG="v${VERSION}"
REPO="${GITHUB_REPOSITORY:?}"
TMP="${RUNNER_TEMP:-$(mktemp -d)}"

if ! gh release view "$TAG" --repo "$REPO" --json isDraft --jq .isDraft | grep -qx true; then
  echo "::error::$TAG is not a draft release; nothing to publish"; exit 1
fi

GATE=()
if [ "${CRISPSORTER_ALLOW_UNSIGNED_WINDOWS:-false}" = true ]; then GATE+=(--allow-unsigned-windows); fi
python3 scripts/check_desktop_release_assets.py --tag "$TAG" --repo "$REPO" --version "$VERSION" "${GATE[@]}"
python3 scripts/check_mobile_release_assets.py --tag "$TAG" --repo "$REPO" --version "$VERSION"

# Checksums over every final asset, regenerated so they match what is published.
SUMS="$TMP/sums"; rm -rf "$SUMS"; mkdir -p "$SUMS"
gh release download "$TAG" --repo "$REPO" --dir "$SUMS" --pattern '*'
rm -f "$SUMS/SHA256SUMS.txt"
(cd "$SUMS" && sha256sum -- * | sort -k2 > "$TMP/SHA256SUMS.txt")
gh release upload "$TAG" "$TMP/SHA256SUMS.txt" --repo "$REPO" --clobber
rm -rf "$SUMS"

NOTES="$TMP/notes.md"
if [ -f "RELEASE_NOTES_${TAG}.md" ]; then
  cp "RELEASE_NOTES_${TAG}.md" "$NOTES"
else
  gh release view "$TAG" --repo "$REPO" --json body --jq .body > "$NOTES"
fi
if [ "${CRISPSORTER_ALLOW_UNSIGNED_WINDOWS:-false}" = true ] && ! grep -q 'Windows packages are unsigned' "$NOTES"; then
  printf '\n\n> **Windows packages are unsigned.** No Windows code-signing identity exists yet; SmartScreen will warn on first launch. Verify downloads against `SHA256SUMS.txt`.\n' >> "$NOTES"
fi
gh release edit "$TAG" --repo "$REPO" --notes-file "$NOTES"
echo "Publishing release ${TAG}…"
gh release edit "$TAG" --repo "$REPO" --draft=false --latest
echo "✓ Published ${TAG}"
