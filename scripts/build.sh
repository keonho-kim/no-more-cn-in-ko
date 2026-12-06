#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")/.."
RUSTC=$(rustup which --toolchain stable rustc)
RUSTDOC=$(rustup which --toolchain stable rustdoc)
export RUSTC RUSTDOC

# 시스템 Rust와 함께 설치된 환경에서도 rustup의 컴파일러와 타깃을 일치시킵니다.
rustup run stable cargo build --locked --release -p no-more-cn-in-ko-wasm --target wasm32-unknown-unknown
module=target/wasm32-unknown-unknown/release/no_more_cn_in_ko_wasm.wasm
mkdir -p dist
if command -v wasm-opt >/dev/null 2>&1; then
  wasm-opt -O3 "$module" -o dist/optimized.wasm
  module=dist/optimized.wasm
fi
rustup run stable cargo run --locked --release -p dictgen -- package "$module"
node scripts/measure.mjs
