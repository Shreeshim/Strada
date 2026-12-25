#!/bin/bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(realpath -m "$1")"
mkdir -p "$root"
cd "$root"
version=26.12.0
archive=poppler-$version.tar.xz
test -f "$archive" || curl -fLsS "https://poppler.freedesktop.org/$archive" -o "$archive"
echo "1c15f3b4ce790e30bc3c4d32d98efb068a4d48701820ea377d257ced083be024  $archive" | sha256sum -c -
tar -xJf "$archive"
flatpak build-init app io.github.shreeshim.Strada org.gnome.Sdk org.gnome.Platform 51
cp "$here/poppler.sh" "poppler-$version/strada-build.sh"
cd "poppler-$version"
flatpak build --filesystem="$PWD" --build-dir="$PWD" ../app bash ./strada-build.sh
