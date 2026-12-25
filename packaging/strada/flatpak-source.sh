#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$(realpath "$1")
toolchain=$(rustc --print sysroot)
mkdir -p target
stage=$(mktemp -d "$PWD/target/flatpak-source.XXXXXX")
git ls-files -z | tar --null -T - -cf - | tar -C "$stage" -xf -
mkdir -p "$stage/.cargo"
(cd "$stage" && cargo vendor --locked vendor >.cargo/config.toml)
flatpak build --unshare=network --filesystem="$stage" --filesystem="$toolchain:ro" \
  --build-dir="$stage" --env=PATH="$toolchain/bin:/app/bin:/usr/bin" \
  --env=CARGO_HOME="$stage/.cargo" --env=PKG_CONFIG_PATH=/app/lib/pkgconfig \
  --env=STRATA_INTEGRATIONS=package --env=STRATA_UPDATER=disabled \
  --env=CARGO_PROFILE_RELEASE_LTO=false --env=CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
  --env=RUSTFLAGS="--remap-path-prefix=$stage=/build" \
  --env=CFLAGS="-ffile-prefix-map=$stage=/build" \
  "$root/app" cargo build --frozen --release --bin strada
install -Dm755 "$stage/target/release/strada" target/flatpak-bin/strada
