#!/bin/sh
# Builds gtk4-layer-shell into target/layer-shell, for releases such as
# Ubuntu 24.04 that do not package it. Then:
#   export PKG_CONFIG_PATH="$PWD/target/layer-shell/lib/pkgconfig"
#   export LD_LIBRARY_PATH="$PWD/target/layer-shell/lib"
set -eu
TAG=v1.1.1
root=$(cd "$(dirname "$0")/.." && pwd)
source="$root/target/layer-shell-src"
[ -d "$source" ] || git clone --depth 1 --branch "$TAG" https://github.com/wmww/gtk4-layer-shell "$source"
[ -f "$source/build/build.ninja" ] || meson setup "$source/build" "$source" \
    --prefix="$root/target/layer-shell" --libdir=lib --buildtype=release \
    -Dexamples=false -Ddocs=false -Dtests=false -Dintrospection=false -Dvapi=false
ninja -C "$source/build" install
