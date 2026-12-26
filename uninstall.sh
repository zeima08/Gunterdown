#!/bin/sh
set -eu
prefix=${1:-"${HOME}/.local"}
if [ ! -x "$prefix/bin/gunterdown" ] && [ ! -d "$prefix/share/gunterdown" ]; then
    echo "No Gunterdown installation at $prefix" >&2
    exit 1
fi
printf 'Remove Gunterdown from %s? [y/N] ' "$prefix"
read -r answer
case "$answer" in y|Y|yes)
    rm -f -- "$prefix/bin/gunterdown" \
        "$prefix/share/applications/gunterdown.desktop" \
        "$prefix/share/man/man1/gunterdown.1.gz"
    for size in 512 256 128 64 48 32; do
        rm -f -- "$prefix/share/icons/hicolor/${size}x${size}/apps/gunterdown.png"
    done
    rm -rf -- "$prefix/share/gunterdown"
    echo 'Uninstalled; user configuration and recovery files retained.' ;;
    *) echo 'Cancelled.' ;;
esac
