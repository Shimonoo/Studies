#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-"$HOME/Library/Android/sdk"}}
ndk=${ANDROID_NDK_HOME:-"$sdk/ndk/28.2.13676358"}
toolchain=
for candidate in "$ndk"/toolchains/llvm/prebuilt/*/bin; do
    if [ -x "$candidate/aarch64-linux-android23-clang" ]; then
        toolchain=$candidate
        break
    fi
done
if [ -z "$toolchain" ]; then
    echo "NDK r28c not found: $ndk" >&2
    echo "Set ANDROID_HOME or ANDROID_NDK_HOME to your SDK or NDK directory." >&2
    exit 1
fi

export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$toolchain/aarch64-linux-android23-clang"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$toolchain/armv7a-linux-androideabi23-clang"
export CARGO_TARGET_DIR="$PWD/target"
cargo build --locked --release --lib --target aarch64-linux-android --target armv7-linux-androideabi

base=android/app/src/main/jniLibs
mkdir -p "$base/arm64-v8a" "$base/armeabi-v7a"
cp target/aarch64-linux-android/release/libretro_snake.so "$base/arm64-v8a/"
cp target/armv7-linux-androideabi/release/libretro_snake.so "$base/armeabi-v7a/"
