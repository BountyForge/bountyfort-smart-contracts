#!/bin/bash
set -e

echo "Building BountyFort contracts..."

cargo build --target wasm32-unknown-unknown --release

echo "Build complete. WASM binaries located in target/wasm32-unknown-unknown/release/"
