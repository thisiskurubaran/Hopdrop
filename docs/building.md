# Building Hopdrop

Everything needs a current stable [Rust](https://rustup.rs).

The scripts put finished apps into `apps/`:

- `Hopdrop.app`: the Mac app (Apple silicon, macOS 15 or later). It keeps
  receiving from the menu bar after its window is closed.
- `Hopdrop-android.apk`: the Android app (Android 7 or later).
- `hopdrop-cli`: the command line, described in [Using Hopdrop](usage.md). To build it for another
  system, run `cargo build --release -p hopdrop` there.

## Android

1. In Android Studio, install the SDK (platform 36) and the NDK.
2. `rustup target add aarch64-linux-android armv7-linux-androideabi`
3. `./build-android.sh` (repeat after any change to the Rust code)
4. Connect a phone with Android 7 or later and USB debugging on.
5. Open `android/` in Android Studio and press Run, or:

       cd android
       JAVA_HOME="/Applications/Android Studio.app/Contents/jbr/Contents/Home" ./gradlew installDebug

The app's ID is `app.hopdrop.in`. Its Kotlin package stays `app.hopdrop`, because
`in` is a reserved word in Kotlin.

## Mac, iPhone and iPad

It is one app for all three, with the ID `app.hopdrop.in` and one target, Hopdrop, in
`apple/Hopdrop.xcodeproj`. Needs Xcode and `brew install xcodegen`.

- `./build-apple.sh` builds it for the Mac into `apps/`.
- `./build-apple.sh dmg` builds it for other people, as a disk image in `apps/`.
  It is not notarized, which needs a "Developer ID" certificate.
- `./build-apple.sh store` archives it for the App Store into `apple/build/store`,
  for iPhone and iPad and for the Mac. It uses the configuration Store, which runs
  the Mac app in Apple's sandbox. Raise `CURRENT_PROJECT_VERSION` for every upload.
- `./build-apple.sh sim` builds it for the iPhone and iPad simulators. This needs
  `rustup target add aarch64-apple-ios-sim`.
- `./test-phone.sh` taps through the app in an iPhone simulator, and
  `./test-phone.sh "iPad Pro 11-inch (M5)"` in an iPad one.
- `./build-apple.sh phone` prepares the project for a real iPhone or iPad. Then open
  the project, choose Hopdrop and the device, and press Run.
  This needs `rustup target add aarch64-apple-ios`.

Change `apple/project.yml`, not the project in Xcode: every build makes the project
from it again. It also sets the signing team, whose account needs the app group
`group.app.hopdrop` for the share extension.

## Windows

GitHub compiles the app in `windows/`, opens it and takes pictures of its pages
(`windows/check-start.ps1`), and it opens on a real PC. If it cannot
start, it says why and keeps the reason in `%LOCALAPPDATA%\Hopdrop\error.txt`.
On Windows, with the .NET 10 SDK and Rust:

    cargo build --release -p hopdrop-bridge
    dotnet publish windows/Hopdrop -c Release -p:Platform=x64 -o out
