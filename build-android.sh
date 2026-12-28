#!/bin/sh
# Build the Rust library for ARM Android phones and put it where Gradle expects it.
set -eu
cd "$(dirname "$0")"

sdk="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
ndk="${ANDROID_NDK_HOME:-$(ls -d "$sdk"/ndk/* 2>/dev/null | sort -V | tail -1)}"
if [ ! -d "$ndk" ]; then
    echo "Android NDK not found. Install it in Android Studio: Settings > Android SDK > SDK Tools." >&2
    exit 1
fi

bin="$(ls -d "$ndk"/toolchains/llvm/prebuilt/*/bin | head -1)"
export CC_aarch64_linux_android="$bin/aarch64-linux-android24-clang"
export AR_aarch64_linux_android="$bin/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
# Android 15 and later devices can use 16 KB memory pages.
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
export CC_armv7_linux_androideabi="$bin/armv7a-linux-androideabi24-clang"
export AR_armv7_linux_androideabi="$bin/llvm-ar"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$CC_armv7_linux_androideabi"

cargo build --locked --release -p hopdrop-bridge \
    --target aarch64-linux-android --target armv7-linux-androideabi
out=android/app/src/main/jniLibs
mkdir -p "$out/arm64-v8a" "$out/armeabi-v7a"
cp target/aarch64-linux-android/release/libhopdrop.so "$out/arm64-v8a/"
cp target/armv7-linux-androideabi/release/libhopdrop.so "$out/armeabi-v7a/"
echo "Built the Rust library into $out"
