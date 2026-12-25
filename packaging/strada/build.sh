#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export STRATA_UPDATER=disabled
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
# Cover C __FILE__ strings in native dependencies as well as Rust paths.
export CFLAGS="${CFLAGS:-} -ffile-prefix-map=$HOME=/build"
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/build"
case "${1:-deb}" in
  deb)
    export STRATA_INTEGRATIONS=runtime
    cargo build --locked --release --bin strada
    packaging/strada/deb.sh
    ;;
  store)
    export STRATA_INTEGRATIONS=package
    cargo build --locked --release --bin strada
    install -Dm755 target/release/strada target/store/strada
    ;;
  *) echo "Usage: $0 deb|store" >&2; exit 2 ;;
esac
