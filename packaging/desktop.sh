#!/usr/bin/env bash
# Optional launcher for this copy only. No MIME or default application changes.
set -eu
here=$(cd -- "$(dirname -- "$0")" && pwd -P)
dir=${XDG_DATA_HOME:-"$HOME/.local/share"}/applications
entry="$dir/io.github.kygwow.IVAView.desktop"
marker="X-IVAView-Owner=$here"
if [[ -e "$entry" ]] && ! grep -Fqx -- "$marker" "$entry"; then
    echo "Another launcher owns $entry" >&2
    exit 1
fi
case ${1:-} in
  install)
    [[ -x "$here/iva-view" && -f "$here/icon.png" ]] || exit 1
    if [[ "$here" =~ [^[:alnum:]._/\ -] ]]; then
        echo "Use a folder without special characters for desktop registration." >&2
        exit 1
    fi
    mkdir -p "$dir"
    tmp=$(mktemp "$dir/.iva.XXXXXX")
    cat > "$tmp" <<EOF
[Desktop Entry]
Type=Application
Name=IVA View
Exec="$here/iva-view" %f
Icon=$here/icon.png
Terminal=false
Categories=Graphics;Viewer;
$marker
EOF
    mv -- "$tmp" "$entry"
    ;;
  remove)
    if [[ -f "$entry" ]]; then rm -- "$entry"; fi
    ;;
  *) echo "Usage: bash desktop.sh install|remove" >&2; exit 2 ;;
esac
