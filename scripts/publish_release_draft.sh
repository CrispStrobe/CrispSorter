#!/usr/bin/env bash
# Verify a release's packages and publish it, or refresh an already published one.
#
# Usage: publish_release_draft.sh <version>
#
# Draft release: every present package is verified, SHA256SUMS.txt is
# regenerated and the release becomes the public Latest release. With
# CRISPSORTER_ALLOW_PARTIAL_RELEASE=true, packages whose builds failed may be
# missing; the notes then list them. At least one package is required.
#
# Published release (CRISPSORTER_REFRESH_PUBLIC=true, after a retried platform
# added its missing package): re-verify, regenerate SHA256SUMS.txt and update
# the list of missing packages. Latest is left unchanged. A draft is skipped.
#
# CRISPSORTER_ALLOW_UNSIGNED_WINDOWS=true accepts the unsigned-labeled Windows
# portable ZIP and states that in the notes. macOS Developer ID signing and
# notarization stay mandatory for every macOS package that is present.
set -euo pipefail
VERSION="${1:?version required}"
TAG="v${VERSION}"
REPO="${GITHUB_REPOSITORY:?}"
TMP="${RUNNER_TEMP:-$(mktemp -d)}"
PARTIAL="${CRISPSORTER_ALLOW_PARTIAL_RELEASE:-false}"
REFRESH="${CRISPSORTER_REFRESH_PUBLIC:-false}"

IS_DRAFT=$(gh release view "$TAG" --repo "$REPO" --json isDraft --jq .isDraft)
if [ "$REFRESH" = true ]; then
  if [ "$IS_DRAFT" = true ]; then echo "$TAG is still a draft; nothing to refresh"; exit 0; fi
elif [ "$IS_DRAFT" != true ]; then
  echo "::error::$TAG is not a draft release; nothing to publish"; exit 1
fi

GATE=()
if [ "${CRISPSORTER_ALLOW_UNSIGNED_WINDOWS:-false}" = true ]; then GATE+=(--allow-unsigned-windows); fi
COMMON=()
if [ "$PARTIAL" = true ] || [ "$REFRESH" = true ]; then COMMON+=(--allow-missing); fi
if [ "$REFRESH" = true ]; then COMMON+=(--allow-public); fi
REPORT="$TMP/package-report.txt"; : > "$REPORT"
python3 scripts/check_desktop_release_assets.py --tag "$TAG" --repo "$REPO" --version "$VERSION" "${GATE[@]}" "${COMMON[@]}" --report "$REPORT"
python3 scripts/check_mobile_release_assets.py --tag "$TAG" --repo "$REPO" --version "$VERSION" "${COMMON[@]}" --report "$REPORT"
if ! grep -q '^present ' "$REPORT"; then
  echo "::error::No verified package exists for $TAG; nothing to publish"; exit 1
fi
MISSING=$(sed -n 's/^missing //p' "$REPORT")
if [ -n "$MISSING" ]; then echo "::warning::Publishing without: $(echo "$MISSING" | tr '\n' ' ')"; fi

# Checksums over every final asset, regenerated so they match what is published.
SUMS="$TMP/sums"; rm -rf "$SUMS"; mkdir -p "$SUMS"
gh release download "$TAG" --repo "$REPO" --dir "$SUMS" --pattern '*'
rm -f "$SUMS/SHA256SUMS.txt"
(cd "$SUMS" && sha256sum -- * | sort -k2 > "$TMP/SHA256SUMS.txt")
gh release upload "$TAG" "$TMP/SHA256SUMS.txt" --repo "$REPO" --clobber
rm -rf "$SUMS"

NOTES="$TMP/notes.md"
if [ "$REFRESH" != true ] && [ -f "RELEASE_NOTES_${TAG}.md" ]; then
  cp "RELEASE_NOTES_${TAG}.md" "$NOTES"
else
  gh release view "$TAG" --repo "$REPO" --json body --jq .body > "$NOTES"
fi
python3 scripts/release_notes_status.py "$NOTES" "$REPORT" "${CRISPSORTER_ALLOW_UNSIGNED_WINDOWS:-false}"
gh release edit "$TAG" --repo "$REPO" --notes-file "$NOTES"
if [ "$REFRESH" = true ]; then
  echo "✓ Refreshed ${TAG}"
else
  echo "Publishing release ${TAG}…"
  gh release edit "$TAG" --repo "$REPO" --draft=false --latest
  echo "✓ Published ${TAG}"
fi
