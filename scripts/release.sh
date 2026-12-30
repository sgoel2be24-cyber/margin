#!/usr/bin/env bash
# Builds a signed Margin: dist/Margin.dmg for people, dist/Margin.zip for the Update button.
# With --publish, also puts both on GitHub, where every copy of Margin finds them.
# Needs the "Margin" signing certificate in the keychain. Installed copies only take updates signed with that same
# certificate, so keep a backup of it, and never put it in this repository.
set -euo pipefail
cd "$(dirname "$0")/.."
stop() { echo "Stopped: $1" >&2; exit 1; }
version=$(sed -n 's/^version = "\(.*\)"/\1/p' app/Cargo.toml | head -1)
[ "$(plutil -extract CFBundleShortVersionString raw app/Info.plist)" = "$version" ] || stop "app/Cargo.toml and app/Info.plist have different versions"
[ -z "${MARGIN_FEED:-}" ] || stop "MARGIN_FEED is set, so this build would look for updates in the wrong place"
if [ "${1:-}" = --publish ]; then
  [ -z "$(git status --porcelain)" ] || stop "there are changes that are not committed"
  git fetch -q origin main --tags
  [ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ] || stop "this is not what is on GitHub's main"
  ! git rev-parse -q --verify "refs/tags/v$version" >/dev/null || stop "v$version is already out; raise the version first"
fi
export SIGN_AS="${SIGN_AS:-$(security find-identity -p codesigning | awk '/"Margin"/ { print $2; exit }')}"
[ -n "$SIGN_AS" ] || stop "the Margin certificate is not in the keychain"

cargo test -p margin-core
scripts/app.sh
app=dist/Margin.app
# Without this, no installed copy could take the next update.
codesign -d -r- "$app" 2>/dev/null | grep -q 'designated => .*certificate' || stop "the app is not signed with a certificate"
stage=$(mktemp -d); trap 'rm -rf "$stage"' EXIT
ditto "$app" "$stage/Margin.app"; ln -s /Applications "$stage/Applications"
rm -f dist/Margin.dmg; hdiutil create -quiet -volname Margin -srcfolder "$stage" -format UDZO dist/Margin.dmg
echo "Margin $version is ready: dist/Margin.dmg and dist/Margin.zip"
if [ "${1:-}" = --publish ]; then
  # The tag goes up with git: gh needs an extra permission to make one in a repository with workflows.
  git tag "v$version" && git push -q origin "v$version"
  gh release create "v$version" dist/Margin.dmg dist/Margin.zip --verify-tag --title "Margin $version" --generate-notes
fi
