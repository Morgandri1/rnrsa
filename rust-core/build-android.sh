#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")"

JNILIBS="../android/src/main/jniLibs"

echo "==> Building aarch64-linux-android..."
cargo build --release --target aarch64-linux-android

echo "==> Building armv7-linux-androideabi..."
cargo build --release --target armv7-linux-androideabi

echo "==> Copying .so files to jniLibs..."
mkdir -p "$JNILIBS/arm64-v8a" "$JNILIBS/armeabi-v7a"

cp target/aarch64-linux-android/release/librnrsa.so "$JNILIBS/arm64-v8a/"
cp target/armv7-linux-androideabi/release/librnrsa.so "$JNILIBS/armeabi-v7a/"

echo "==> Done"
