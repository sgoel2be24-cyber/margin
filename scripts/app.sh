#!/usr/bin/env bash
# Builds dist/Margin.app and dist/Margin.zip for Apple silicon and Intel.
# On a Mac this uses Xcode's command line tools. On Linux it uses LLVM's linker and rcodesign.
set -euo pipefail
cd "$(dirname "$0")/.."
mac=$([ "$(uname)" = Darwin ] && echo 1 || echo)
if [ -n "$mac" ]; then export MACOSX_DEPLOYMENT_TARGET=13.0; else . scripts/env-mac.sh; fi
rustup target add aarch64-apple-darwin x86_64-apple-darwin >/dev/null 2>&1 || true
cargo build --release -p margin --target aarch64-apple-darwin --target x86_64-apple-darwin

app=dist/Margin.app
rm -rf "$app" dist/Margin.zip; mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
arm=target/aarch64-apple-darwin/release/margin; intel=target/x86_64-apple-darwin/release/margin
cp app/Info.plist "$app/Contents/"; cp app/assets/Margin.icns "$app/Contents/Resources/"; printf 'APPL????' > "$app/Contents/PkgInfo"
if [ -n "$mac" ]; then
  lipo -create "$arm" "$intel" -output "$app/Contents/MacOS/Margin"
  codesign --force --options runtime --sign "${SIGN_AS:--}" "$app"
  ditto -c -k --keepParent "$app" dist/Margin.zip
else
  rcodesign macho-universal-create -o "$app/Contents/MacOS/Margin" "$arm" "$intel"
  chmod 755 "$app/Contents/MacOS/Margin"
  rcodesign sign "$app"
  (cd dist && zip -qry Margin.zip Margin.app)
fi
echo "Built $app"
