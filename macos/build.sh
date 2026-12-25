#!/bin/bash
# Run on an Apple Silicon Mac with Xcode command line tools and native Rust.
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=14.0
target=aarch64-apple-darwin
cargo build --release --locked --target "$target" -p iva-view -p iva-core -p iva-mat73 -p iva-arrays
out="target/$target/release"
stage=${IVA_STAGE:-$(mktemp -d "$PWD/target/IVA.XXXXXX")}
app="$stage/IVA View.app"
contents="$app/Contents"
mkdir -p "$contents"/{MacOS,Resources,Helpers,PlugIns}
cp "$out/iva-view" "$contents/Helpers/"
# Keep text notices out of Helpers, which codesign treats as nested code.
cp LICENSE THIRD_PARTY.md HDF5-LICENSE.txt packaging/DISTRIBUTION.txt "$contents/Resources/"
python3 tools/bundle_notices.py "$target" "$contents/Resources/RUST-NOTICES.txt"
mkdir -p "$contents/Helpers/Codecs"
cp "$out/libiva_arrays.dylib" "$out/libiva_mat73.dylib" "$contents/Helpers/Codecs/"
xcrun clang -O3 -dynamiclib -arch arm64 -mmacosx-version-min=14.0 macos/imageio.c \
    -framework ImageIO -framework CoreGraphics -framework CoreFoundation \
    -install_name @rpath/libiva_imageio.dylib -o "$contents/Helpers/Codecs/libiva_imageio.dylib"
swift=(xcrun swiftc -O -target arm64-apple-macos14.0 -swift-version 5)
"${swift[@]}" macos/main.swift -o "$contents/MacOS/IVAView"
icons="$stage/View.iconset"
mkdir "$icons"
for n in 16 32 128 256 512; do
    sips -z "$n" "$n" macos/master.png --out "$icons/icon_${n}x$n.png" >/dev/null
    sips -z "$((n*2))" "$((n*2))" macos/master.png --out "$icons/icon_${n}x$n@2x.png" >/dev/null
done
cp macos/small.png "$icons/icon_16x16.png"
iconutil -c icns "$icons" -o "$contents/Resources/View.icns"
plist() {
cat >"$1/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleName</key><string>$2</string>
<key>CFBundleExecutable</key><string>$2</string>
<key>CFBundleIdentifier</key><string>kr.ac.snu.iil.ivaview$3</string>
<key>CFBundlePackageType</key><string>$4</string>
<key>CFBundleVersion</key><string>9</string>
<key>CFBundleShortVersionString</key><string>0.6.0</string>
<key>LSMinimumSystemVersion</key><string>14.0</string>
$5
</dict></plist>
EOF
plutil -lint "$1/Info.plist"
}
plist "$contents" IVAView "" APPL '<key>CFBundleIconFile</key><string>View.icns</string>
<key>CFBundleDisplayName</key><string>IVA View</string>
<key>NSHighResolutionCapable</key><true/>
<key>CFBundleDocumentTypes</key><array><dict>
<key>CFBundleTypeRole</key><string>Viewer</string>
<key>LSHandlerRank</key><string>Alternate</string>
<key>LSItemContentTypes</key><array><string>public.image</string><string>public.tiff</string></array>
</dict></array>'
python3 macos/documents.py "$contents/Info.plist"
plutil -lint "$contents/Info.plist"
sign=(codesign --force --sign "${IVA_SIGN_IDENTITY:--}")
"${sign[@]}" "$contents/Helpers/Codecs/libiva_arrays.dylib"
"${sign[@]}" "$contents/Helpers/Codecs/libiva_mat73.dylib"
"${sign[@]}" "$contents/Helpers/Codecs/libiva_imageio.dylib"
"${sign[@]}" "$contents/Helpers/iva-view"
for kind in thumbnail preview; do
    if [[ "$kind" == thumbnail ]]; then
        class=IVAThumbnail
        flag=THUMB
        attr='<key>QLThumbnailMinimumDimension</key><integer>0</integer>'
    else
        class=IVAPreview
        flag=PREVIEW
        attr='<key>QLSupportsSearchableItems</key><false/>'
    fi
    bundle="$contents/PlugIns/$class.appex"
    mkdir -p "$bundle/Contents/MacOS"
    "${swift[@]}" -D "$flag" -module-name "$class" -application-extension -parse-as-library \
        -import-objc-header macos/preview.h macos/Provider.swift "$out/libiva_core.a" \
        -framework Quartz -framework QuickLookThumbnailing -Xlinker -e -Xlinker _NSExtensionMain \
        -o "$bundle/Contents/MacOS/$class"
    plist "$bundle/Contents" "$class" ".$kind" XPC! "<key>NSExtension</key><dict>
    <key>NSExtensionPointIdentifier</key><string>com.apple.quicklook.$kind</string>
    <key>NSExtensionPrincipalClass</key><string>$class</string>
    <key>NSExtensionAttributes</key><dict>$attr
    <key>QLSupportedContentTypes</key><array><string>public.tiff</string></array></dict></dict>"
    "${sign[@]}" --entitlements macos/extension.entitlements "$bundle"
done
"${sign[@]}" "$app"
codesign --verify --deep --strict "$app"
python3 macos/check.py "$contents/Helpers/Codecs/libiva_imageio.dylib"
if [[ -z "${IVA_STAGE:-}" ]]; then
    ditto -c -k --keepParent "$app" "$stage/IVA-View-arm64.zip"
    echo "$stage/IVA-View-arm64.zip"
fi
