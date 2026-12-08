#!/usr/bin/env bash
# Compila el control para el navegador y copia el modelo: ./compila.sh (necesita rustup target add wasm32-unknown-unknown)
set -e; cd "$(dirname "$0")"; cp ../ia/decision/red.bin red.bin; cp ../ia/vision/red.bin red2.bin; cp ../ia/vision/ojo.bin ojo.bin
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS='-C target-feature=+simd128' CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER=lld cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/brazo_sim.wasm ../web/public/brazo.wasm; cp brazo.xml ../web/public/
