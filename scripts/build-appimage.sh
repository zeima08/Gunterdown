#!/bin/sh
# Construit l'AppImage portable à partir du binaire Rust.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
target=${TARGET:-x86_64-unknown-linux-musl}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
cargo build --release --target "$target"
binary="target/$target/release/gunterdown"
stage="target/appimage/AppDir"
rm -rf "$stage"
mkdir -p "$stage/usr/bin" "$stage/usr/share/applications" \
    "$stage/usr/share/icons/hicolor/512x512/apps" "$stage/usr/share/doc/gunterdown"
cp "$binary" "$stage/usr/bin/gunterdown"
cp assets/gunterdown.desktop "$stage/gunterdown.desktop"
cp assets/gunterdown.desktop "$stage/usr/share/applications/gunterdown.desktop"
cp assets/icons/gunterdown-512.png "$stage/gunterdown.png"
cp assets/icons/gunterdown-512.png "$stage/usr/share/icons/hicolor/512x512/apps/gunterdown.png"
cp LICENSE THIRD_PARTY_LICENSES assets/data/dicts/CC-BY-SA-4.0.txt "$stage/usr/share/doc/gunterdown/"
cat > "$stage/AppRun" <<'APPRUN'
#!/bin/sh
exec "$APPDIR/usr/bin/gunterdown" "$@"
APPRUN
chmod +x "$stage/AppRun"
if [ -z "${APPIMAGETOOL:-}" ]; then
    if command -v appimagetool >/dev/null 2>&1; then
        APPIMAGETOOL=$(command -v appimagetool)
    else
        echo "appimagetool est requis : définissez APPIMAGETOOL ou installez-le dans le PATH." >&2
        exit 1
    fi
fi
mkdir -p dist
ARCH=${ARCH:-x86_64} APPIMAGE_EXTRACT_AND_RUN=${APPIMAGE_EXTRACT_AND_RUN:-1} \
    "$APPIMAGETOOL" "$stage" "dist/gunterdown-${version}-x86_64.AppImage"
