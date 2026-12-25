#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
version=$(awk -F'"' '/^version = / { print $2; exit }' Cargo.toml)
arch=$(dpkg --print-architecture)
mkdir -p target/dist
out="$PWD/target/dist/strada_${version}_${arch}.deb"
tree="$(mktemp -d "$PWD/target/deb.XXXXXX")"
packaging/strada/assets.sh "$tree/pkg/usr"
cd "$tree"
mkdir -p debian pkg/DEBIAN
echo 'Source: strada' > debian/control
deps=$(dpkg-shlibdeps -O -e"pkg/usr/bin/strada" | sed -n 's/^shlibs:Depends=//p')
test -n "$deps"
cat >pkg/DEBIAN/control <<EOF
Package: strada
Version: $version
Architecture: $arch
Maintainer: Strada contributors <Shreeshim@users.noreply.github.com>
Section: utils
Priority: optional
Installed-Size: $(du -sk pkg/usr | cut -f1)
Depends: $deps, shared-mime-info, ffmpeg, bubblewrap, gstreamer1.0-plugins-base, gstreamer1.0-plugins-good
Recommends: gvfs, gvfs-backends, gstreamer1.0-libav, gstreamer1.0-gtk4, xdg-utils
Homepage: https://github.com/Shreeshim/Strada
Description: Tabbed file manager with floating previews
 Browse folders in columns, open previews with Space, zoom and pan
 images and videos, and monitor file transfers in the background.
EOF
chmod 755 pkg pkg/DEBIAN
(cd pkg && find usr -type f -print0 | LC_ALL=C sort -z | xargs -0 md5sum > DEBIAN/md5sums)
dpkg-deb --root-owner-group --build pkg "$out"
