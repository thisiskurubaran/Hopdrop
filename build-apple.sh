#!/bin/sh
# Build the app for the Mac, or with "sim" for the iPhone and iPad simulators. "phone"
# prepares the project for a real iPhone or iPad, which Xcode then signs and installs.
# Needs Xcode, and xcodegen (brew install xcodegen).
set -eu
cd "$(dirname "$0")"

case "${1:-mac}" in
mac)
    MACOSX_DEPLOYMENT_TARGET=15.0 cargo build --release -p hopdrop-bridge
    # Otherwise the linker prefers the shared library, which the app lacks.
    rm -f target/release/libhopdrop.dylib
    destination="generic/platform=macOS" ;;
sim)
    IPHONEOS_DEPLOYMENT_TARGET=18.0 cargo rustc --release -p hopdrop-bridge \
        --target aarch64-apple-ios-sim --lib --crate-type staticlib
    destination="generic/platform=iOS Simulator" ;;
phone)
    IPHONEOS_DEPLOYMENT_TARGET=18.0 cargo rustc --release -p hopdrop-bridge \
        --target aarch64-apple-ios --lib --crate-type staticlib
    (cd apple && xcodegen --quiet)
    echo "Now open apple/Hopdrop.xcodeproj, pick Hopdrop and your iPhone or iPad, and press Run."
    exit ;;
*)
    echo "usage: $0 [mac|sim|phone]" >&2
    exit 2 ;;
esac

cd apple
xcodegen --quiet
xcodebuild -project Hopdrop.xcodeproj -scheme Hopdrop -configuration Release \
    -destination "$destination" -derivedDataPath build -quiet build
if [ "${1:-mac}" = mac ]; then
    mkdir -p ../apps
    rm -rf ../apps/Hopdrop.app
    ditto build/Build/Products/Release/Hopdrop.app ../apps/Hopdrop.app
    echo "Built apps/Hopdrop.app"
else
    echo "Built apple/build/Build/Products/Release-iphonesimulator/Hopdrop.app"
fi
