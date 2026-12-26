#!/bin/sh
# Install the Rust binary, launcher data and desktop integration in a prefix.
set -eu
prefix=${1:-"${HOME}/.local"}
source_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
binary=${BINARY:-}
if [ -z "$binary" ]; then
    for candidate in \
        "$source_dir/target/x86_64-unknown-linux-musl/release/gunterdown" \
        "$source_dir/target/release/gunterdown"; do
        if [ -x "$candidate" ]; then
            binary=$candidate
            break
        fi
    done
fi
if [ -z "$binary" ] || [ ! -x "$binary" ]; then
    echo "Binaire Rust introuvable ; construisez-le avec : cargo build --release" >&2
    exit 1
fi
if [ -e "$prefix/bin/gunterdown" ] || [ -e "$prefix/share/gunterdown" ]; then
    echo "Installation already exists at $prefix; uninstall it first." >&2
    exit 1
fi
mkdir -p "$prefix/bin" "$prefix/share/gunterdown" \
    "$prefix/share/applications" "$prefix/share/man/man1" \
    "$prefix/share/icons/hicolor/512x512/apps" \
    "$prefix/share/icons/hicolor/256x256/apps" \
    "$prefix/share/icons/hicolor/128x128/apps" \
    "$prefix/share/icons/hicolor/64x64/apps" \
    "$prefix/share/icons/hicolor/48x48/apps" \
    "$prefix/share/icons/hicolor/32x32/apps"
cp "$binary" "$prefix/bin/gunterdown"
chmod 755 "$prefix/bin/gunterdown"
cp "$source_dir/assets/gunterdown.desktop" "$prefix/share/applications/gunterdown.desktop"
for size in 512 256 128 64 48 32; do
    cp "$source_dir/assets/icons/gunterdown-$size.png" \
        "$prefix/share/icons/hicolor/${size}x${size}/apps/gunterdown.png"
done
gzip -c "$source_dir/man/gunterdown.1" > "$prefix/share/man/man1/gunterdown.1.gz"
cp "$source_dir/LICENSE" "$source_dir/THIRD_PARTY_LICENSES" \
    "$source_dir/assets/data/dicts/CC-BY-SA-4.0.txt" "$prefix/share/gunterdown/"
cp "$source_dir/uninstall.sh" "$prefix/share/gunterdown/uninstall.sh"
chmod 755 "$prefix/share/gunterdown/uninstall.sh"
echo "Installed: $prefix/bin/gunterdown"
"$prefix/bin/gunterdown" --version
