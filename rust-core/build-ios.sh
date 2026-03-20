#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")"

echo "==> Building aarch64-apple-ios (device)..."
cargo build --release --target aarch64-apple-ios

echo "==> Building aarch64-apple-ios-sim (simulator)..."
cargo build --release --target aarch64-apple-ios-sim

DEVICE_LIB="target/aarch64-apple-ios/release/librnrsa.a"
SIM_LIB="target/aarch64-apple-ios-sim/release/librnrsa.a"
HEADER="target/release/rnrsa.h"
OUTPUT_DIR="target/RnRsa.xcframework"

# Build for host to generate header via cbindgen
echo "==> Generating C header..."
cargo build --release 2>/dev/null || true
if [ ! -f "$HEADER" ]; then
    echo "Warning: header not found at $HEADER, checking alternate location..."
    HEADER=$(find target -name "rnrsa.h" -print -quit 2>/dev/null || echo "")
    if [ -z "$HEADER" ]; then
        echo "Error: rnrsa.h not generated"
        exit 1
    fi
fi

rm -rf "$OUTPUT_DIR"

echo "==> Creating XCFramework..."
xcodebuild -create-xcframework \
    -library "$DEVICE_LIB" -headers "$(dirname "$HEADER")" \
    -library "$SIM_LIB" -headers "$(dirname "$HEADER")" \
    -output "$OUTPUT_DIR"

echo "==> Done: $OUTPUT_DIR"
