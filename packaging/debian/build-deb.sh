#!/bin/sh
# Builds dist/linux-desktop-engine_<version>_<arch>.deb
set -eu
cd "$(dirname "$0")/../.."
ID=io.github.pedroo123.LinuxDesktopEngine
UUID=linux-desktop-engine@pedroo123.github.io
NAME=linux-desktop-engine
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
arch=$(dpkg --print-architecture)
bundled=""
# Only a system-wide install counts: a locally built copy that was exported for
# development still has to be put inside the package.
if ! env -u PKG_CONFIG_PATH pkg-config --exists gtk4-layer-shell-0; then
    scripts/build-layer-shell.sh
    bundled="$PWD/target/layer-shell/lib"
    export PKG_CONFIG_PATH="$bundled/pkgconfig"
    export RUSTFLAGS="-C link-arg=-Wl,-rpath,/usr/lib/$NAME"
fi
cargo build --release

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
chmod 755 "$stage"
install -Dm755 target/release/$NAME "$stage/usr/bin/$NAME"
install -Dm644 packaging/$ID.desktop "$stage/usr/share/applications/$ID.desktop"
install -Dm644 packaging/$ID.metainfo.xml "$stage/usr/share/metainfo/$ID.metainfo.xml"
install -Dm644 packaging/$ID.svg "$stage/usr/share/icons/hicolor/scalable/apps/$ID.svg"
install -Dm644 LICENSE "$stage/usr/share/doc/$NAME/copyright"
for file in gnome-extension/$UUID/*; do
    install -Dm644 "$file" "$stage/usr/share/gnome-shell/extensions/$UUID/$(basename "$file")"
done
depends="libc6, libgtk-4-1, libadwaita-1-0, libgtk-4-media-gstreamer, libwayland-client0"
if [ -n "$bundled" ]; then
    install -d "$stage/usr/lib/$NAME"
    cp -a "$bundled"/libgtk4-layer-shell.so* "$stage/usr/lib/$NAME/"
else
    depends="$depends, libgtk4-layer-shell0"
fi
install -d "$stage/DEBIAN" dist
cat > "$stage/DEBIAN/control" <<CONTROL
Package: $NAME
Version: $version
Architecture: $arch
Maintainer: pedroo123 <pedroo123@users.noreply.github.com>
Depends: $depends
Section: utils
Priority: optional
Description: Seasonal desktop themes with moving wallpapers and a dock pet
 For the COSMIC and GNOME desktops.
CONTROL
dpkg-deb --build --root-owner-group "$stage" "dist/${NAME}_${version}_${arch}.deb"
