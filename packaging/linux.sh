#!/usr/bin/env bash
# Run from the source root with bash packaging/linux.sh.
set -euo pipefail
[[ $(uname -sm) == "Linux x86_64" ]] || { echo "Requires Linux x86_64"; exit 1; }
export CMAKE_POLICY_VERSION_MINIMUM=3.5
cargo build --release --locked --workspace
out=dist/IVA-View-Linux-x86_64.tar.gz
mkdir -p dist
stage=$(mktemp -d)
app="$stage/IVAView"
mkdir -p "$app/Codecs"
cp target/release/iva-view "$app/"
cp target/release/libiva_{arrays,mat73}.so "$app/Codecs/"
cp LICENSE THIRD_PARTY.md HDF5-LICENSE.txt packaging/DISTRIBUTION.txt src/icon.png "$app/"
python3 tools/bundle_notices.py x86_64-unknown-linux-gnu "$app/RUST-NOTICES.txt"
cat > "$app/README.txt" <<'EOF'
IVA View for Linux x86-64 (experimental)
Extract the entire folder. Run ./iva-view or ./iva-view "/path/to/image".
Keep Codecs alongside the executable for HDF5, MAT v7.3 and array support.
Test target: Ubuntu 22.04 x86-64 with a Vulkan driver and X11 or XWayland.
Install a desktop portal for the file chooser and curl for manual update checks.
This package has no installer. Remove its folder to uninstall.
https://github.com/kygwow/IVAView
EOF
tar -C "$stage" -czf "$out" IVAView
echo "$out"
