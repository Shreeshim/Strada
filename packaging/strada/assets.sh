#!/bin/bash
set -euo pipefail
prefix=$1
id=io.github.shreeshim.Strada
install -Dm755 "${2:-target/release/strada}" "$prefix/bin/strada"
install -Dm644 "data/$id.desktop" "$prefix/share/applications/$id.desktop"
install -Dm644 "data/$id.metainfo.xml" "$prefix/share/metainfo/$id.metainfo.xml"
install -Dm644 "data/icons/scalable/apps/$id.svg" "$prefix/share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 data/brand/strada.png "$prefix/share/icons/hicolor/512x512/apps/$id.png"
install -Dm644 LICENSE "$prefix/share/doc/strada/copyright"
install -Dm644 THIRD_PARTY_LICENSES.md "$prefix/share/doc/strada/THIRD_PARTY_LICENSES.md"
install -Dm644 -t "$prefix/share/doc/strada/licenses" data/licenses/*
