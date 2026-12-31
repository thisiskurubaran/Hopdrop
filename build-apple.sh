#!/bin/sh
# Build the app for the Mac, or with "sim" for the iPhone and iPad simulators. "phone"
# prepares the project for a real iPhone or iPad, which Xcode then signs and installs.
# "dmg" builds the Mac app and packs it for other people. "store" makes the archives for
# the App Store, which Xcode signs and uploads: open them, or see docs/building.md.
# Needs Xcode, and xcodegen (brew install xcodegen).
set -eu
cd "$(dirname "$0")"

case "${1:-mac}" in
mac|dmg)
    # The app for other people should not name the folders of this Mac.
    if [ "${1:-mac}" = dmg ]; then
        export RUSTFLAGS="--remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$PWD=/hopdrop"
    fi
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
store)
    export RUSTFLAGS="--remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$PWD=/hopdrop"
    MACOSX_DEPLOYMENT_TARGET=15.0 cargo build --locked --release -p hopdrop-bridge
    rm -f target/release/libhopdrop.dylib
    IPHONEOS_DEPLOYMENT_TARGET=18.0 cargo rustc --locked --release -p hopdrop-bridge \
        --target aarch64-apple-ios --lib --crate-type staticlib
    cd apple
    xcodegen --quiet
    for system in iOS macOS; do
        xcodebuild archive -project Hopdrop.xcodeproj -scheme Hopdrop -configuration Store \
            -destination "generic/platform=$system" -derivedDataPath build -quiet \
            -archivePath "build/store/Hopdrop-$system.xcarchive" -allowProvisioningUpdates
        echo "Built apple/build/store/Hopdrop-$system.xcarchive"
    done
    exit ;;
*)
    echo "usage: $0 [mac|dmg|sim|phone|store]" >&2
    exit 2 ;;
esac

# Nobody should attach a debugger to the app that other people get.
debuggable=YES
[ "${1:-mac}" != dmg ] || debuggable=NO

cd apple
xcodegen --quiet
xcodebuild -project Hopdrop.xcodeproj -scheme Hopdrop -configuration Release \
    -destination "$destination" -derivedDataPath build -quiet \
    CODE_SIGN_INJECT_BASE_ENTITLEMENTS="$debuggable" build
if [ "${1:-mac}" != sim ]; then
    mkdir -p ../apps
    rm -rf ../apps/Hopdrop.app
    ditto build/Build/Products/Release/Hopdrop.app ../apps/Hopdrop.app
    echo "Built apps/Hopdrop.app"
    if [ "${1:-mac}" = dmg ]; then
        version=$(plutil -extract CFBundleShortVersionString raw ../apps/Hopdrop.app/Contents/Info.plist)
        image="../apps/Hopdrop-$version-mac.dmg"
        folder=$(mktemp -d)
        chmod 755 "$folder"
        ditto ../apps/Hopdrop.app "$folder/Hopdrop.app"
        ln -s /Applications "$folder/Applications"
        hdiutil create -quiet -ov -volname Hopdrop -srcfolder "$folder" -fs APFS -format ULFO "$image"
        rm -r "$folder"
        echo "Built ${image#../}"
    fi
else
    echo "Built apple/build/Build/Products/Release-iphonesimulator/Hopdrop.app"
fi
