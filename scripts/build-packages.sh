#!/bin/sh
# Construit les trois formats Linux : .deb, .rpm et .AppImage.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
"$root/scripts/build-deb.sh"
"$root/scripts/build-rpm.sh"
"$root/scripts/build-appimage.sh"
