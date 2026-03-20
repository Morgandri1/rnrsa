command -v rustup  >/dev/null 2>&1 || fail "rustup not found — install from https://rustup.rs"

rustup target add \
  aarch64-apple-ios \
  aarch64-apple-ios-sim \
  x86_64-apple-ios \
  aarch64-linux-android \
  armv7-linux-androideabi \
  2>/dev/null || true

ok "Rust targets installed"
  
cd rust-core

echo "======== Building iOS XCFramework ========"

# iOS — produces an XCFramework
./build-ios.sh

echo "======== Building Android JNI bridge ========"

# Android — copies .so files to android/src/main/jniLibs/
./build-android.sh