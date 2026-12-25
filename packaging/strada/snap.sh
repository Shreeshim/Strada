#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
mkdir -p target/dist
tree=$(mktemp -d "$PWD/target/snap.XXXXXX")
chmod 755 "$tree"
mkdir -p "$tree/gnome-platform" "$tree/meta/gui"
packaging/strada/assets.sh "$tree/usr" target/store/strada
install -Dm755 packaging/strada/launch "$tree/bin/launch"
install -m644 packaging/strada/snap.yaml "$tree/meta/snap.yaml"
install -m644 data/brand/strada.png "$tree/meta/gui/icon.png"
sed 's|^Icon=.*|Icon=${SNAP}/meta/gui/icon.png|' data/io.github.shreeshim.Strada.desktop > "$tree/meta/gui/strada.desktop"
python3 packaging/strada/snap-media.py "$tree"
snap pack --check-skeleton "$tree"
snap pack "$tree" target/dist
