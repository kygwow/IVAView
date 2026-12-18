#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
[[ $(uname -sm) == "Darwin arm64" ]] || { echo "Run on Apple Silicon"; exit 1; }
export CMAKE_POLICY_VERSION_MINIMUM=3.5
export MACOSX_DEPLOYMENT_TARGET=14.0
mkdir -p dist
work=$(mktemp -d "$PWD/dist/build.XXXXXXXX")
export IVA_STAGE="$work"
bash macos/build.sh
mkdir "$work/payload"
mv "$work/IVA View.app" "$work/payload/"
ln -s /Applications "$work/payload/Applications"
disk() {
    local name="IVA-$1-macOS-arm64.dmg"
    hdiutil create -quiet -format UDZO -volname "IVA $1" -srcfolder "$work/payload" "$work/$name"
    codesign --force --sign "${IVA_SIGN_IDENTITY:--}" "$work/$name"
    codesign --verify --strict "$work/$name"
    # A disk image helper may still hold the newly signed file on CI.
    for delay in 1 2 4 8 16; do
        if hdiutil verify "$work/$name"; then
            break
        fi
        if [[ $delay == 16 ]]; then
            return 1
        fi
        sleep "$delay"
    done
    mv -f "$work/$name" dist/
    (cd dist && shasum -a 256 "$name" > "$name.sha256")
}
disk View
echo "View disk image ready in dist/"
