#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")/.."
RUSTC=$(rustup which --toolchain stable rustc)
RUSTDOC=$(rustup which --toolchain stable rustdoc)
export RUSTC RUSTDOC
rustup run stable cargo test --locked -p no-more-cn-in-ko
sh scripts/build.sh
(cd bindings/ts && npm ci && npm test)
(cd bindings/go && go test -race ./...)
