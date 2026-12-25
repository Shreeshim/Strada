#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
root="$(realpath "$1")"
id=io.github.shreeshim.Strada
mkdir -p target/dist
tree=$(mktemp -d "$PWD/target/flatpak.XXXXXX")
cp -a "$root/app" "$tree/app"
packaging/strada/assets.sh "$tree/app/files" target/flatpak-bin/strada
flatpak build-finish --command=strada --share=ipc --share=network --socket=wayland \
  --socket=fallback-x11 --socket=pulseaudio --device=dri --filesystem=home \
  --filesystem=/media --filesystem=/mnt --filesystem=/run/media \
  --filesystem=xdg-run/gvfs --talk-name=org.gtk.vfs.* --talk-name=org.freedesktop.FileManager1 \
  "$tree/app"
flatpak build-export "$tree/repo" "$tree/app" stable
flatpak build-bundle "$tree/repo" target/dist/strada-1.0.1-x86_64.flatpak "$id" stable \
  --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo
