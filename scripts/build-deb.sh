#!/bin/sh
# Construit le paquet .deb à partir du binaire Rust.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
target=${TARGET:-x86_64-unknown-linux-musl}
cargo build --release --target "$target"
mkdir -p dist
cargo deb --target "$target" --no-build --no-strip -o dist
