# Hopdrop

Send files, folders and text between Macs, iPhones, Android phones and Windows
PCs, on the same network or not. Dropped transfers continue where they stopped.

Free and open source under the [MIT license](LICENSE). No account, no ads, no
statistics. Website, privacy policy and help: https://thisiskurubaran.github.io/Hopdrop/

This is version 0.1, an early version: see [Known limits](#known-limits).

The logo is in `brand/`: an "h" whose arch is the hop, and a dot for the drop.

## Use it

The build scripts below put finished apps into `apps/`:

- `Hopdrop.app`: the Mac app (Apple silicon, macOS 15 or later). It keeps
  receiving from the menu bar after its window is closed.
- `Hopdrop-android.apk`: the Android app (Android 7 or later).
- `hopdrop-cli`: the command line, described below. To build it for another
  system, run `cargo build --release -p hopdrop` there.

| Command | What it does |
|---|---|
| `send <files or folders>` | Shows a code to scan. Scanning it pairs the device |
| `send <files> --to "Pixel 9"` | Asks a device to accept. Takes a name, ID or IP address. Repeat `--to` for several |
| `text "hello" --to "Pixel 9"` | Sends text |
| `receive --to ~/Downloads` | Waits for others to send, and asks before accepting. Answer with numbers to take only those files |
| `receive <code>` / `receive --last` | Fetches with a code, or from the last paired device |
| `link <files>` | Shares through a web page, for devices without the app. `--pin` requires a PIN, `--https` encrypts |
| `inbox --to ~/Downloads` | Lets browsers send files and text here. Takes `--pin` and `--https` too |
| `history` | Lists what was received. `--clear` empties the list |
| `nearby`, `devices`, `forget <id>` | Lists nearby or paired devices, or unpairs one |

`receive --yes` accepts from paired devices without asking. `receive --pin 2468`
asks devices you don't know for that PIN. `--local-only`
contacts no outside server. `--relay-only` forces the path used when no direct
one exists.

To contact no outside server from the apps, turn on "Local network only".

In the apps, choose what to send, then who gets it. Or tap a device first.

- What: files, folders, photos, text, the clipboard, and on Android installed
  apps. "Add more" combines them. Text that goes with files becomes a file.
- From elsewhere: the share sheet on phones. On the Mac, the share menu of other
  apps (turn on "Show in the share menu" in Settings first), dropping files on the
  window or Dock icon, or "Open With" in Finder. On Windows, dropping on the window.
- Who: one device, several at once ("Select"), a code, or a web link with an
  optional PIN (yours or a random one), encryption, and approval of each visitor.
- Favorites keep a device at hand under your own name for it. They grant nothing
  unless "Accept from known devices" is on.
- If a device does not show up, search again, or enter its address.

Receiving, in the apps:

- Accept everything, or choose files and give them other names first. Offers of
  more than 1000 files can only be accepted whole.
- On the Mac, ⌘↩ accepts and Esc declines. With a keyboard on Android, Ctrl+Enter
  accepts.
- On the Mac, "Open at login" keeps Hopdrop ready in the menu bar.
- "Accept from known devices" skips the question for paired devices and
  favorites. It is off at first.
- "Accept from everyone" skips it for all. "Ask new devices for a PIN" makes
  unknown devices give a PIN first. After five wrong ones, all wait a minute.
- Turning "Receiving" off hides the device and refuses everything.
- "Receive through a link" opens a page where any browser on the network can drop
  files or text. It takes the same options as sharing a link.
- Files go to Downloads, on iPhones to Hopdrop's own folder, or to a folder you
  choose in Settings.
- On phones, pictures and videos go to Photos or the gallery. Settings turns this
  off. Those inside a received folder stay in that folder.
- "Received" lists the last 100 things that arrived. Clearing it keeps the files.
  Settings can turn the list off.

Settings also holds the device's name, type, model and address; language, theme,
any main color and animations; and under Advanced (on the Mac: Network) a fixed port, the network to
use, the search time and a restart. Help pages explain problems, ways to send,
privacy and what is new. They are one file: `bridge/src/help.json`.

The apps and web pages speak English and 32 other languages, and follow the system
or browser until you choose one. The command line and the Windows app are English
only.

Update every device: the apps cannot exchange files with builds from before 0.6 of the
old numbering, which ended at 0.7 when the apps started again at 0.1.

## Build the Android app

1. In Android Studio, install the SDK (platform 36) and the NDK.
2. `rustup target add aarch64-linux-android armv7-linux-androideabi`
3. `./build-android.sh` (repeat after any change to the Rust code)
4. Connect a phone with Android 7 or later and USB debugging on.
5. Open `android/` in Android Studio and press Run, or:

       cd android
       JAVA_HOME="/Applications/Android Studio.app/Contents/jbr/Contents/Home" ./gradlew installDebug

The app's ID is `app.hopdrop.in`. Its Kotlin package stays `app.hopdrop`, because
`in` is a reserved word in Kotlin.

## Build the Mac, iPhone and iPad app

It is one app for all three, with the ID `app.hopdrop.in` and one target, Hopdrop, in
`apple/Hopdrop.xcodeproj`. Needs Xcode and `brew install xcodegen`.

- `./build-apple.sh` builds it for the Mac into `apps/`.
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

## Build the Windows app

The app in `windows/` compiles on GitHub but has never been run, so expect to fix
things.
On Windows, with the .NET 10 SDK and Rust:

    cargo build --release -p hopdrop-bridge
    dotnet publish windows/Hopdrop -c Release -p:Platform=x64 -o out

## Layout

- `core/`: identity, pairing, discovery, transfer, resume and web links.
- `cli/`: the command line.
- `bridge/`: what every app calls: JSON commands in, JSON status out.
- `apple/`: the Mac, iPhone and iPad app. `Shared/ContentView.swift` holds the
  areas (Send, Receive and Settings), which are tabs on iPhone and a sidebar on the Mac,
  `Shared/Palette.swift` the colors, `Share/` the entry in
  the share menu.
- `android/`: the Android app.
- `windows/`: the Windows app. `MainWindow.xaml` holds the pages, `Sending.cs`,
  `Receiving.cs`, `Transfer.cs` and `Settings.cs` what they do, `App.xaml` the colors,
  `Art.cs` the drawings.
- `site/`: the website.
- `store/`: texts and pictures for the app stores.
- `lang/`: the translations, one file per language. Run `python3 lang/update.py`
  after changing any text: it lists what a language lacks.

## How it works

- Each device has a key pair, and iroh encrypts every connection end to end.
  Relays carry encrypted data and cannot read it.
- Files always flow one way: the receiver dials the sender and fetches. To start
  from the sending side, the sender first sends an invitation.
- Unfinished downloads live in a hidden folder named after their content. Files
  move into place only after every one matches its BLAKE3 hash.
- Listening devices also answer on TCP port 53418 (up to 53421) with their ID, so
  that they can be found by address where multicast is blocked. The ID is only a
  hint: the device must still prove it.
- A code holds the sender's address and a random secret that admits one device.
  Accepting an invitation from an unpaired device does not pair with it.

## Known limits

- The translations were made by an AI and no native speaker has checked them.
- The Android app's new screens have been drawn with sample data and checked by
  eye, but not tried on a phone.
- The automatic tests for iPhone and iPad run in the simulator.
- The Linux and Windows command lines are built and tested on GitHub
  (`.github/workflows/build.yml`), but have not been tried by hand.
- The Mac app is not notarized, so other Macs will warn before opening it.
- iPhones need Apple's multicast permission to find nearby devices. Without it,
  use codes. iOS also pauses transfers soon after the app leaves the screen.
- One transfer at a time. The phone app must be open to be offered something.
- A nearby device can call itself anything. Pair by code when that matters.
- Web links are plain HTTP unless "Encrypt" is on. Someone watching the network
  could then see the PIN and the files. With encryption, browsers show a warning,
  because nobody vouches for a certificate that the device made itself.
- Uploads from a browser are checked for size but, unlike transfers between
  apps, not by hash, and they start over if they are cut off.
- The Windows app speaks English only, has one color, and is not in the share menu.
- Android's newest Material 3 needs SDK 37. This uses the version for SDK 36.
- Folders sent from a phone are limited to 800 files. Empty folders are skipped.
- iroh's free public relays are throttled and meant for testing. A real product
  needs its own relay or a paid one.
- By default, iroh's public servers see device IDs and IP addresses, though not
  file names or contents.

## Take part

See [CONTRIBUTING.md](CONTRIBUTING.md). Report security problems by email, as
[SECURITY.md](SECURITY.md) explains.
